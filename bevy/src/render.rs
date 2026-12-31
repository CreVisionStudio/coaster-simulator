//! Custom render-quality pipeline: frame-time driven tiers with hysteresis.
//!
//! The simulation keeps running at full rate; only the shadow pipeline
//! (map resolution, cascade count, shadow distance) scales. Each tier has
//! its own frame-time thresholds with a wide hysteresis gap, tuned so a
//! device running at 10-20fps settles in the middle tiers instead of being
//! pinned to the roughest one: Low is only for sustained sub-15fps, and
//! even Low keeps two cascades so near shadows stay readable. Degrading
//! sheds far cascades/distance before map resolution, which is the least
//! noticeable order. `COASTER_QUALITY=high|balanced|eco|low` pins a tier,
//! `auto` (the default) adapts. Android starts at Balanced because mobile
//! GPUs pay much more for 2048px x 4-cascade shadow maps.
use bevy::{
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
    window::PrimaryWindow,
};

const DEGRADE_SECS: f32 = 0.8;
const RECOVER_SECS: f32 = 12.;
const COOLDOWN_SECS: f32 = 2.;

/// Project a world point into window logical pixels. The 3D camera
/// renders into a scaled offscreen target, so `world_to_viewport`
/// returns coordinates in that target's (smaller) pixel space, while
/// touch/mouse positions and HUD layout are in window pixels. Mixing
/// the two made every projected hit test land toward the top-left
/// corner at Eco/Low, which killed the control-panel buttons.
pub fn world_to_window(
    camera: &Camera,
    xf: &GlobalTransform,
    pos: Vec3,
    window_size: Vec2,
) -> Option<Vec2> {
    let pt = camera.world_to_viewport(xf, pos).ok()?;
    let viewport = camera.logical_viewport_size().unwrap_or(window_size);
    Some(pt * window_size / viewport.max(Vec2::ONE))
}

/// Inverse of [`world_to_window`] for `viewport_to_world` inputs:
/// convert a window-pixel position into render-target pixels.
pub fn window_to_viewport(camera: &Camera, pos: Vec2, window_size: Vec2) -> Vec2 {
    let viewport = camera.logical_viewport_size().unwrap_or(window_size);
    pos * viewport / window_size.max(Vec2::ONE)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    High,
    Balanced,
    Eco,
    Low,
}
impl Tier {
    pub fn label(self) -> &'static str {
        match self {
            Tier::High => "High",
            Tier::Balanced => "Balanced",
            Tier::Eco => "Eco",
            Tier::Low => "Low",
        }
    }
    fn shadow_size(self) -> usize {
        match self {
            Tier::High => 2048,
            Tier::Balanced => 1024,
            Tier::Eco => 512,
            Tier::Low => 512,
        }
    }
    pub fn msaa(self) -> Msaa {
        match self {
            Tier::High => Msaa::Sample4,
            Tier::Balanced => Msaa::Off,
            // MSAA is pure fill-rate cost; at Eco/Low the resolution
            // scale below hides aliasing more cheaply.
            Tier::Eco | Tier::Low => Msaa::Off,
        }
    }
    /// Internal render-resolution scale (window logical size is kept,
    /// so UI layout is unchanged). Fill rate is the bottleneck on
    /// handheld GPUs, so this is the biggest lever at low tiers.
    pub fn scale(self) -> f32 {
        if let Ok(v) = std::env::var("COASTER_SCALE")
            && let Ok(v) = v.parse::<f32>()
        {
            return v.clamp(0.05, 1.);
        }
        match self {
            Tier::High => 1.,
            Tier::Balanced => 0.75,
            // Eco was 0.5 with shadows on: on the target tablet it
            // sat at 20fps while Low peaked at 35, a cliff instead
            // of a step. 0.42 narrows the gap.
            Tier::Eco => 0.42,
            Tier::Low => 0.28,
        }
    }
    fn cascades(self) -> CascadeShadowConfig {
        let (num_cascades, maximum_distance, first_cascade_far_bound) = match self {
            Tier::High => (4, 150., 10.),
            Tier::Balanced => (2, 90., 10.),
            Tier::Eco => (1, 45., 45.),
            // One short cascade at Low: shadow rendering re-draws the
            // whole park, so cascade count/distance is the expensive
            // part on weak GPUs; 512px over 55m still reads as shadows.
            Tier::Low => (1, 55., 55.),
        };
        CascadeShadowConfigBuilder {
            num_cascades,
            maximum_distance,
            first_cascade_far_bound,
            ..default()
        }
        .build()
    }
    fn worse(self) -> Self {
        match self {
            Tier::High => Tier::Balanced,
            Tier::Balanced => Tier::Eco,
            _ => Tier::Low,
        }
    }
    fn better(self) -> Self {
        match self {
            Tier::Low => Tier::Eco,
            Tier::Eco => Tier::Balanced,
            _ => Tier::High,
        }
    }
    /// Smoothed frame time above which this tier steps down (~45/29/22fps).
    /// Eco used to tolerate down to 15fps, so a tablet running Eco at
    /// 20fps (Low peaked at 35) was stuck there forever: too slow to
    /// recover, too fast to degrade.
    fn degrade_above(self) -> f32 {
        match self {
            Tier::High => 0.022,
            Tier::Balanced => 0.034,
            Tier::Eco => 0.046,
            Tier::Low => f32::INFINITY,
        }
    }
    /// Smoothed frame time below which this tier steps back up. The gap to
    /// the next tier's degrade threshold is the hysteresis band: Low only
    /// probes Eco again after sustained >27fps, and Eco only holds if it
    /// stays above ~22fps, so the pair cannot flap quickly.
    fn recover_below(self) -> f32 {
        match self {
            Tier::High => 0.,
            Tier::Balanced => 0.018,
            Tier::Eco => 0.026,
            Tier::Low => 0.037,
        }
    }
}

/// Offscreen 3D render target, upscaled by a fullscreen UI image.
/// Fill rate is the handheld bottleneck, so tiers render the 3D scene
/// at a fraction of window resolution while HUD stays native.
#[derive(Resource)]
pub struct SceneTarget {
    pub image: Handle<Image>,
    pub base: UVec2,
    pub camera: Entity,
    pub node: Entity,
    /// Replaced targets kept alive for a few seconds. Resizing the
    /// image in place destroys the GPU texture the previous frame's
    /// command buffers still reference, which traps (SIGTRAP in the
    /// Vulkan thread) on some Android drivers at tier transitions.
    retired: Vec<(Handle<Image>, u32)>,
}
impl SceneTarget {
    pub fn new(image: Handle<Image>, base: UVec2, camera: Entity, node: Entity) -> Self {
        Self {
            image,
            base,
            camera,
            node,
            retired: Vec::new(),
        }
    }
}

#[derive(Resource)]
pub struct Quality {
    tier: Tier,
    auto: bool,
    ema: f32,
    over: f32,
    under: f32,
    cooldown: f32,
    applied: Option<Tier>,
}
impl Default for Quality {
    fn default() -> Self {
        let (tier, auto) = match std::env::var("COASTER_QUALITY").as_deref() {
            Ok("high") => (Tier::High, false),
            Ok("balanced") => (Tier::Balanced, false),
            Ok("eco") => (Tier::Eco, false),
            Ok("low") => (Tier::Low, false),
            _ if cfg!(target_os = "android") => (Tier::Eco, true),
            _ => (Tier::High, true),
        };
        Self {
            tier,
            auto,
            ema: 1. / 30.,
            over: 0.,
            under: 0.,
            cooldown: 0.,
            applied: None,
        }
    }
}
impl Quality {
    pub fn tier(&self) -> Tier {
        self.tier
    }
    /// Feed one frame time; returns true when the tier changed.
    fn tick(&mut self, dt: f32) -> bool {
        if !self.auto || dt <= 0. {
            return false;
        }
        // Clamp instead of ignoring long frames: at <=4fps every
        // frame is >0.25s, and ignoring them meant the tier never
        // degraded on exactly the devices that need it most.
        let dt = dt.min(0.5);
        self.ema += (dt - self.ema) * 0.2;
        if self.cooldown > 0. {
            self.cooldown -= dt;
            return false;
        }
        if self.ema > self.tier.degrade_above() {
            self.over += dt;
            self.under = 0.;
        } else if self.ema < self.tier.recover_below() {
            self.under += dt;
            self.over = 0.;
        } else {
            self.over = 0.;
            self.under = 0.;
        }
        let next = if self.over >= DEGRADE_SECS && self.tier != Tier::Low {
            Some(self.tier.worse())
        } else if self.under >= RECOVER_SECS && self.tier != Tier::High {
            Some(self.tier.better())
        } else {
            None
        };
        match next {
            Some(tier) => {
                self.tier = tier;
                self.over = 0.;
                self.under = 0.;
                self.cooldown = COOLDOWN_SECS;
                true
            }
            None => false,
        }
    }
}

pub fn update(
    time: Res<Time>,
    mut quality: ResMut<Quality>,
    mut shadow_map: ResMut<DirectionalLightShadowMap>,
    mut sun: Single<&mut CascadeShadowConfig>,
    mut camera: Single<
        (
            &mut Msaa,
            &mut bevy::core_pipeline::tonemapping::Tonemapping,
        ),
        With<Camera3d>,
    >,
    window: Single<&Window, With<PrimaryWindow>>,
    mut sun_light: Single<&mut DirectionalLight>,
    mut variants: Query<(
        &crate::park::FlatMaterial,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    target: Option<ResMut<SceneTarget>>,
    mut images: ResMut<Assets<Image>>,
    mut targets: Query<&mut bevy::camera::RenderTarget>,
    mut nodes: Query<&mut ImageNode>,
) {
    quality.tick(time.delta_secs());
    let mut resized = false;
    let mut target = target;
    if let Some(target) = &mut target {
        target.retired.retain_mut(|(_, frames)| {
            *frames = frames.saturating_sub(1);
            *frames > 0
        });
        // Track window resizes/rotation: the base size was captured
        // once at startup, so a rotated tablet kept rendering at
        // the old aspect and stretching it over the new window.
        let physical = window.resolution.physical_size();
        if physical.x >= 16 && physical.y >= 16 && physical != target.base {
            target.base = physical;
            resized = true;
        }
    }
    let tier_changed = quality.applied != Some(quality.tier);
    if tier_changed {
        quality.applied = Some(quality.tier);
        shadow_map.size = quality.tier.shadow_size();
        **sun = quality.tier.cascades();
        *camera.0 = quality.tier.msaa();
        *camera.1 = if matches!(quality.tier, Tier::Eco | Tier::Low) {
            bevy::core_pipeline::tonemapping::Tonemapping::None
        } else {
            bevy::core_pipeline::tonemapping::Tonemapping::ReinhardLuminance
        };
        // Shadow pass re-draws the park; at Low it costs more than
        // the shadows are worth on a handheld GPU.
        sun_light.shadow_maps_enabled = quality.tier != Tier::Low;
        let flat = quality.tier != Tier::High;
        for (variant, mut material) in &mut variants {
            material.0 = if flat {
                variant.1.clone()
            } else {
                variant.0.clone()
            };
        }
    }
    // Window dimensions affect the offscreen target, not the shadow
    // cascades, lighting pipeline or thousands of material bindings.
    if resized || tier_changed {
        if let Some(target) = &mut target {
            let size = (target.base.as_vec2() * quality.tier.scale())
                .as_uvec2()
                .max(UVec2::splat(16));
            let current = images.get(&target.image).map(|image| {
                UVec2::new(
                    image.texture_descriptor.size.width,
                    image.texture_descriptor.size.height,
                )
            });
            if current != Some(size) {
                // Swap in a fresh image instead of resizing in place;
                // the old handle is retired for a few seconds so the
                // GPU texture outlives in-flight command buffers.
                let mut image = Image::new_fill(
                    bevy::render::render_resource::Extent3d {
                        width: size.x,
                        height: size.y,
                        depth_or_array_layers: 1,
                    },
                    bevy::render::render_resource::TextureDimension::D2,
                    &[0, 0, 0, 255],
                    bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
                    bevy::asset::RenderAssetUsages::default(),
                );
                image.sampler = bevy::image::ImageSampler::linear();
                image.texture_descriptor.usage |=
                    bevy::render::render_resource::TextureUsages::RENDER_ATTACHMENT
                        | bevy::render::render_resource::TextureUsages::COPY_SRC;
                let new_image = images.add(image);
                if let Ok(mut render_target) = targets.get_mut(target.camera) {
                    *render_target = bevy::camera::RenderTarget::Image(new_image.clone().into());
                }
                if let Ok(mut node) = nodes.get_mut(target.node) {
                    node.image = new_image.clone();
                }
                let old = std::mem::replace(&mut target.image, new_image);
                target.retired.push((old, 300));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn auto(tier: Tier) -> Quality {
        Quality {
            tier,
            auto: true,
            ..Quality::default()
        }
    }
    #[test]
    fn degrades_under_sustained_load_and_recovers_slowly() {
        let mut q = auto(Tier::High);
        // 30fps: drops out of High but is not bad enough for Eco/Low.
        for _ in 0..600 {
            q.tick(1. / 30.);
        }
        assert_eq!(q.tier, Tier::Balanced);
        // Sustained 10fps eventually reaches Low.
        for _ in 0..2000 {
            q.tick(1. / 10.);
        }
        assert_eq!(q.tier, Tier::Low);
        // Fast frames alone do not bounce it straight back up.
        for _ in 0..300 {
            q.tick(1. / 240.);
        }
        assert_eq!(q.tier, Tier::Low);
        // Sustained headroom eventually recovers one tier at a time.
        for _ in 0..12000 {
            q.tick(1. / 240.);
        }
        assert_eq!(q.tier, Tier::High);
    }
    #[test]
    fn handheld_fps_settles_above_low() {
        // A steady 24fps holds Eco (above its ~22fps degrade line).
        let mut q = auto(Tier::Balanced);
        for _ in 0..3000 {
            q.tick(1. / 24.);
        }
        assert_eq!(q.tier, Tier::Eco);
    }
    #[test]
    fn eco_at_20fps_degrades_to_low() {
        // Regression: Eco at 20fps used to be a dead zone (degrade
        // line was 15fps, recover line 30fps) and stuck forever,
        // even though Low on the same device peaked at 35fps.
        let mut q = auto(Tier::Eco);
        for _ in 0..600 {
            q.tick(1. / 20.);
        }
        assert_eq!(q.tier, Tier::Low);
        // Low at a sustained 35fps eventually probes Eco again.
        for _ in 0..3000 {
            q.tick(1. / 35.);
        }
        assert_eq!(q.tier, Tier::Eco);
    }
    #[test]
    fn very_slow_frames_still_degrade() {
        // 3fps frames are >0.25s; they must still count, or a
        // struggling device never leaves its starting tier.
        let mut q = auto(Tier::Eco);
        for _ in 0..60 {
            q.tick(1. / 3.);
        }
        assert_eq!(q.tier, Tier::Low);
    }
    #[test]
    fn pinned_tier_never_changes() {
        let mut q = Quality {
            tier: Tier::High,
            auto: false,
            ..Quality::default()
        };
        for _ in 0..5000 {
            assert!(!q.tick(1. / 10.));
        }
        assert_eq!(q.tier, Tier::High);
    }
    #[test]
    fn shadow_sizes_are_powers_of_two() {
        for tier in [Tier::High, Tier::Balanced, Tier::Eco, Tier::Low] {
            assert!(tier.shadow_size().is_power_of_two());
        }
    }
}

/// Start compilation as soon as queued draws are known. Let Bevy prepare
/// buffers and bindings concurrently, then finish before the first draw.
pub fn prepare_pipelines(app: &mut App) {
    use bevy::render::{
        Render, RenderApp, RenderSystems,
        render_resource::{CachedPipelineState, PipelineCache},
    };
    let profile = std::env::var_os("COASTER_PROFILE").is_some();
    app.sub_app_mut(RenderApp).add_systems(
        Render,
        (
            (|mut cache: ResMut<PipelineCache>| cache.process_queue())
                .after(RenderSystems::Queue)
                .before(RenderSystems::Prepare),
            (move |mut cache: ResMut<PipelineCache>| {
                let start = std::time::Instant::now();
                // Late specializations can arrive during Prepare. Wait for
                // active tasks only, never shaders still awaiting assets.
                cache.process_queue();
                // Keep the Windows event loop responsive during slow driver
                // compilation. Bevy retries unfinished pipelines next frame.
                let budget = if cfg!(target_os = "windows") {
                    std::time::Duration::from_millis(2)
                } else {
                    std::time::Duration::from_secs(3)
                };
                while start.elapsed() < budget
                    && cache.waiting_pipelines().next().is_some()
                    && cache
                        .pipelines()
                        .any(|p| matches!(p.state, CachedPipelineState::Creating(_)))
                {
                    std::thread::sleep(std::time::Duration::from_micros(250));
                    cache.process_queue();
                }
                if profile && start.elapsed().as_millis() > 0 {
                    println!("PIPELINE_WAIT {:?}", start.elapsed());
                }
            })
            .after(RenderSystems::Prepare)
            .before(RenderSystems::Render),
        ),
    );
}

/// Match Bevy's render phases to the CPU instance builder, including after
/// device recovery. Otherwise a capable adapter still queues indirect draws.
pub fn cpu_instances(app: &mut App) {
    use bevy::render::{
        RenderApp, RenderStartup,
        batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport},
        init_gpu_resource,
    };
    app.sub_app_mut(RenderApp)
        .insert_resource(GpuPreprocessingSupport {
            max_supported_mode: GpuPreprocessingMode::None,
        })
        .add_systems(
            RenderStartup,
            (|mut support: ResMut<GpuPreprocessingSupport>| {
                support.max_supported_mode = GpuPreprocessingMode::None;
            })
            .after(init_gpu_resource::<GpuPreprocessingSupport>),
        );
}

// RenderPlugin has selected the actual adapter by finish(). MeshRenderPlugin
// reads preprocessing support in its own finish(), so run before PbrPlugin.
pub struct AdapterPolicy(pub bool);

pub(crate) fn intel_uhd(vendor: u32, name: &str) -> bool {
    vendor == 0x8086 && name.to_ascii_uppercase().contains("UHD")
}

impl Plugin for AdapterPolicy {
    fn build(&self, _: &mut App) {}

    fn finish(&self, app: &mut App) {
        let adapter = app
            .world()
            .resource::<bevy::render::renderer::RenderAdapterInfo>();
        if std::env::var_os("COASTER_BENCH").is_some() {
            println!("BENCH_DEVICE gpu={:?} backend={:?} driver={:?} info={:?}",
                adapter.name, adapter.backend, adapter.driver, adapter.driver_info);
        }
        if self.0 || (cfg!(windows) && intel_uhd(adapter.vendor, &adapter.name)) {
            eprintln!(
                "Startup: CPU mesh preparation and VSync on {}",
                adapter.name
            );
            cpu_instances(app);
            app.add_systems(
                PreStartup,
                |mut window: Single<&mut Window, With<PrimaryWindow>>| {
                    window.present_mode = bevy::window::PresentMode::AutoVsync;
                },
            );
        }
    }
}

#[derive(Clone, Copy, Default)]
struct RenderProgress {
    frames: u32,
    pending: usize,
}

impl RenderProgress {
    fn ready(self) -> bool {
        self.frames >= 2 && self.pending == 0
    }

    fn reveal(self, seconds: u64) -> bool {
        // Give slow first draws a chance to finish. Still allow a window to
        // surface if a driver needs a visible swapchain to make progress.
        self.ready() || (self.frames >= 2 && seconds >= 10) || seconds >= 20
    }
}

#[test]
fn reveal_distinguishes_slow_first_draw_from_optional_shaders() {
    let mut progress = RenderProgress::default();
    assert!(!progress.reveal(10));
    assert!(progress.reveal(20));
    progress.frames = 1;
    assert!(!progress.reveal(11));
    progress.frames = 2;
    progress.pending = 1;
    assert!(!progress.reveal(9));
    assert!(progress.reveal(10));
    assert!(!progress.ready());
    progress.pending = 0;
    assert!(progress.reveal(0));
}

pub fn reveal_after_render(app: &mut App, started: std::time::Instant) {
    use bevy::render::{Render, RenderApp, RenderSystems, render_resource::PipelineCache};
    use std::sync::{Arc, Mutex};

    let progress = Arc::new(Mutex::new(RenderProgress::default()));
    let signal = progress.clone();
    app.sub_app_mut(RenderApp).add_systems(
        Render,
        (move |cache: Res<PipelineCache>, mut state: Local<RenderProgress>| {
            if state.ready() {
                return;
            }
            state.frames += 1;
            state.pending = cache.waiting_pipelines().count();
            *signal.lock().unwrap() = *state;
            if state.frames == 1 || state.ready() {
                eprintln!(
                    "Startup: renderer frames={} pending={} elapsed_ms={:.3}",
                    state.frames, state.pending, started.elapsed().as_secs_f64() * 1000.
                );
            }
        })
        .after(RenderSystems::Render),
    );
    app.add_systems(
        Update,
        move |mut window: Single<&mut Window, With<PrimaryWindow>>,
              mut shown: Local<bool>,
              mut start: Local<Option<std::time::Instant>>| {
            if *shown {
                return;
            }
            let elapsed = start.get_or_insert_with(std::time::Instant::now).elapsed();
            let state = *progress.lock().unwrap();
            if state.reveal(elapsed.as_secs()) {
                eprintln!(
                    "Startup: showing window {}x{} ready={} reveal_ms={:.3} frames={} pending={}",
                    window.physical_width(),
                    window.physical_height(),
                    state.ready(),
                    started.elapsed().as_secs_f64() * 1000.,
                    state.frames,
                    state.pending,
                );
                window.visible = true;
                *shown = true;
            }
        },
    );
}

#[test]
fn uhd_policy_excludes_other_adapters() {
    assert!(intel_uhd(32902, "Intel(R) UHD Graphics"));
    assert!(intel_uhd(0x8086, "Intel UHD Graphics 620"));
    assert!(!intel_uhd(0x8086, "Intel Arc A750"));
    assert!(!intel_uhd(0x10de, "UHD"));
}
