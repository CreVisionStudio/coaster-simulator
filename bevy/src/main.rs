mod diagnostics;
mod people;
#[macro_use]
mod locale;
mod course;
mod day;
mod decor;
mod editor;
mod elements;
mod game;
mod guide;
mod hud;
mod land;
mod lane;
mod light;
mod lamps;
mod sky;
mod office;
mod park;
mod parts;
mod photo;
mod rails;
mod render;
mod ride;
mod second;
mod sound;
mod temple;
mod touch;
mod walk;
use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    render::{
        RenderPlugin,
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::{PresentMode, WindowResolution},
};
#[cfg(target_os = "android")]
fn extract_android_assets() {
    // The game reads data/ via std::fs; on Android those files ship
    // as APK assets, so unpack them once into internal storage and
    // run from there.
    use std::io::Read;
    let Some(app) = bevy_android::ANDROID_APP.get() else { return };
    let Some(base) = app.internal_data_path() else { return };
    let marker = base.join("data/.extracted-lamps1");
    if !marker.exists() {
        let manager = app.asset_manager();
        for dir in ["data", "data/people", "data/sound"] {
            let Ok(cdir) = std::ffi::CString::new(dir) else { continue };
            let Some(mut listing) = manager.open_dir(&cdir) else { continue };
            let names: Vec<std::ffi::CString> = listing.by_ref().collect();
            for name in names {
                let file = name.to_string_lossy().into_owned();
                let rel = format!("{dir}/{file}");
                let Ok(cpath) = std::ffi::CString::new(rel.clone()) else { continue };
                let Some(mut asset) = manager.open(&cpath) else { continue };
                let dest = base.join(&rel);
                if let Some(parent) = dest.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if let Ok(mut out) = std::fs::File::create(&dest) {
                    let _ = std::io::copy(&mut asset, &mut out);
                }
            }
        }
        let _ = std::fs::write(&marker, b"1");
    }
    let _ = std::env::set_current_dir(&base);
    // SAFETY: called before any threads are spawned.
    unsafe { std::env::set_var("XDG_DATA_HOME", &base) };
}

// Select the backend before Bevy creates a device. AdapterPolicy runs too
// late to prevent a native crash during Vulkan device creation.
fn select_dx12(windows: bool, compatibility: bool, explicit_backend: bool) -> bool {
    windows && (compatibility || !explicit_backend)
}

#[test]
fn windows_backend_policy() {
    assert!(select_dx12(true, false, false));
    assert!(select_dx12(true, true, true));
    assert!(select_dx12(true, true, false));
    assert!(!select_dx12(true, false, true));
    assert!(!select_dx12(false, true, false));
    assert!(!select_dx12(false, false, false));
}

#[bevy_main]
fn main() {
    let started = std::time::Instant::now();
    diagnostics::start();
    #[cfg(target_os = "android")]
    extract_android_assets();
    #[cfg(target_os = "windows")]
    {
        if let Ok(exe) = std::env::current_exe()
            && let Some(folder) = exe.parent()
            && folder.join("data/park.bin").is_file()
        {
            std::env::set_current_dir(folder).expect("Cannot access game folder");
        }

    }
    let (day, save_status) = if std::env::var_os("COASTER_BENCH_SWITCH").is_some() {
        (day::Day::default(), office::SaveStatus::Normal)
    } else {
        office::load()
    };
    let compatibility = std::env::var_os("COASTER_COMPAT").is_some();
    if compatibility {
        eprintln!("Compatibility: preparing mesh instances on the CPU");
    }
    use bevy::render::settings::{Backends, WgpuSettings};
    let mut gpu = WgpuSettings::default();
    if select_dx12(cfg!(windows), compatibility, Backends::from_env().is_some()) {
        gpu.backends = Some(Backends::DX12);
    }
    #[cfg(windows)]
    eprintln!("Startup: requested graphics backends {:?}", gpu.backends);
    let mut app = App::new();
    let mut pools = bevy::app::TaskPoolPlugin::default();
    // Leave CPU capacity for rendering and gameplay on smaller machines.
    if std::thread::available_parallelism().is_ok_and(|n| n.get() >= 4) {
        pools.task_pool_options.async_compute.min_threads = 2;
    }
    app.insert_resource(ClearColor(Color::srgb_u8(151, 197, 232)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.88, 0.93, 1.),
            brightness: 800.,
            ..default()
        })
        .init_resource::<render::Quality>()
        .init_resource::<photo::Album>()
        .init_resource::<touch::Pad>()
        .init_resource::<temple::Temple>()
        .init_resource::<second::Second>()
        .init_resource::<walk::Walker>()
        .init_resource::<ride::Track>()
        .init_resource::<ride::Ride>()
        .insert_resource(day)
        .insert_resource(save_status)
        .add_plugins(
            DefaultPlugins
                .set(pools)
                .add_before::<bevy::pbr::PbrPlugin>(render::AdapterPolicy(compatibility))
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "遺跡探検トロッコ".into(),
                        visible: !(cfg!(windows) || compatibility),
                        resolution: WindowResolution::new(1280, 720),
                        present_mode: if compatibility {
                            PresentMode::AutoVsync
                        } else {
                            PresentMode::AutoNoVsync
                        },
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: gpu.into(),
                    synchronous_pipeline_compilation: false,
                    ..default()
                }),
        );
    #[cfg(target_os = "windows")]
    eprintln!("Startup: plugins registered, preparing renderer");
    if cfg!(windows) || compatibility {
        render::reveal_after_render(&mut app, started);
    }
    render::prepare_pipelines(&mut app);
    diagnostics::install(&mut app);
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_PORTRAITS").is_some() {
        app.add_systems(Startup, (photo::setup_flash, people::portraits))
            .add_systems(Last, verify)
            .run();
        return;
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_CATALOG").is_some() {
        app.add_systems(
            Startup,
            (photo::setup_flash, decor::catalog_load, decor::catalog_view).chain(),
        )
        .add_systems(Last, verify)
        .run();
        return;
    }
    app.add_plugins(game::GamePlugin)
        .add_systems(Last, verify)
        .run();
}
fn scene(
    mut commands: Commands,
    walker: Res<walk::Walker>,
    quality: Res<render::Quality>,
    mut images: ResMut<Assets<Image>>,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
) {
    // Android may report a placeholder physical size before the
    // surface is ready; never create a zero-sized render target.
    let base = window.resolution.physical_size().max(UVec2::splat(16));
    let initial = (base.as_vec2() * quality.tier().scale())
        .as_uvec2()
        .max(UVec2::splat(16));
    let mut image = Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: initial.x,
            height: initial.y,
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
    let target = images.add(image);
    let camera = commands
        .spawn((
            Camera3d::default(),
            bevy::camera::RenderTarget::Image(target.clone().into()),
            bevy::light::Skybox {
                brightness: 1. / bevy::camera::Exposure::default().exposure(),
                ..default()
            },
            light::reflections(&mut images),
            DistanceFog::default(),
            Projection::Perspective(PerspectiveProjection {
                fov: 72f32.to_radians(),
                near: 0.05,
                far: 700.,
                ..default()
            }),
            Tonemapping::ReinhardLuminance,
            quality.tier().msaa(),
            walker.view(),
        ))
        .id();
    // UI camera renders HUD at native resolution over the upscaled
    // 3D target image.
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: bevy::camera::ClearColorConfig::None,
            ..default()
        },
        bevy::ui::IsDefaultUiCamera,
    ));
    let node = commands
        .spawn((
            ImageNode::new(target.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100.),
                height: percent(100.),
                ..default()
            },
            GlobalZIndex(-1),
        ))
        .id();
    commands.insert_resource(render::SceneTarget::new(target, base, camera, node));
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1., 0.9, 0.77),
            illuminance: 13500.,
            shadow_maps_enabled: true,
            ..default()
        },
        bevy::light::CascadeShadowConfig::default(),
        Transform::from_xyz(-24., 35., 13.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
fn verify(
    mut flash: Single<&mut PointLight, With<photo::PhotoFlash>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
    mut frame: Local<u32>,
    mut day: ResMut<day::Day>,
    mut previous: Local<Option<std::time::Instant>>,
    mut samples: Local<Vec<f64>>,
) {
    #[cfg(target_os = "windows")]
    {
        static FRAMES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = FRAMES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if matches!(n, 0 | 9 | 59) {
            eprintln!("Startup: simulation frame {}", n + 1);
        }
    }
    // COASTER_BENCH=<frames>: skip 5 warmup frames by default, then print average FPS
    // over the next <frames> frames and exit. Used for VM/device perf checks.
    if let Ok(n) = std::env::var("COASTER_BENCH") {
        let n = n.parse::<u32>().unwrap_or(60).clamp(1, 1_000_000);
        let warmup = std::env::var("COASTER_WARMUP")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(5)
            .clamp(1, 100_000);
        *frame += 1;
        let now = std::time::Instant::now();
        if *frame > warmup {
            let dt = now.duration_since(previous.unwrap()).as_secs_f64();
            samples.push(dt);
            if std::env::var_os("COASTER_FRAME_LOG").is_some() {
                println!("FRAME {} ms={:.3}", samples.len(), dt * 1000.);
            }
        }
        *previous = Some(now);
        if samples.len() >= n as usize {
            if std::env::var_os("COASTER_BENCH_SWITCH").is_some() {
                let window = diagnostics::switch_window(&samples);
                println!(
                    "SWITCH_WINDOW frames={} first_ms={:.3} peak_ms={:.3}",
                    window.len(),
                    window[0] * 1000.,
                    window.iter().copied().fold(0., f64::max) * 1000.
                );
            }
            let secs = samples.iter().sum::<f64>();
            samples.sort_unstable_by(|a, b| b.total_cmp(a));
            let count = samples.len().div_ceil(100);
            let low = count as f64 / samples[..count].iter().sum::<f64>();
            let fps = samples.len() as f64 / secs;
            println!(
                "BENCH frames={n} secs={secs:.3} fps={fps:.3} low1={low:.3} max_ms={:.3} warmup={warmup}",
                samples[0] * 1000.
            );
            exit.write(AppExit::Success);
        } else if *frame == warmup + n / 2 && std::env::var_os("COASTER_BENCH_SWITCH").is_some() {
            if std::env::var_os("CHECK_PURCHASE").is_some()
                && std::env::var_os("COASTER_SHOT").is_some()
            {
                day.replace_track(2);
                assert_eq!(day.office.prefab, 2);
            } else {
                day.office.prefab = 2;
            }
            println!("SWITCH after={}", samples.len());
        }
        return;
    }
    let Ok(path) = std::env::var("COASTER_SHOT") else {
        return;
    };
    *frame += 1;
    let purchase = std::env::var_os("CHECK_PURCHASE").is_some();
    if purchase && *frame == 15 {
        day.replace_track(2);
        assert_eq!(day.office.prefab, 2);
    }
    let photo_check = std::env::var_os("CHECK_PHOTO").is_some();
    if *frame == 8 && std::env::var_os("CHECK_WALK").is_some() {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("{path}.later.png")));
    }
    if *frame == if purchase { 20 } else if photo_check { 10 } else { 5 } {
        if std::env::var_os("CHECK_FLASH").is_some() {
            flash.intensity = photo::Pulse::default().fire();
        }
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    if *frame == if purchase { 26 } else if photo_check { 16 } else { 12 } {
        exit.write(AppExit::Success);
    }
}
fn check_view(
    mut day: ResMut<day::Day>,
    mut walker: ResMut<walk::Walker>,
    mut r: ResMut<ride::Ride>,
    mut t: ResMut<ride::Track>,
) {
    if std::env::var_os("COASTER_SHOT").is_some()
        && let Ok(view) = std::env::var("CHECK_SCENERY")
    {
        if view == "temple-entrance" {
            day.office.temple = Some(course::Plan::preset(1));
            day.office.levels[..3].fill(1);
            day.temple_ready = true;
        }
        day.office.tutorial_done = true;
        r.done = true;
        day.enter(&mut r);
        (walker.pos, walker.yaw, walker.pitch) = match view.as_str() {
            "snacks" => (Vec3::new(17.8, 0., 21.8), 0.055, 0.046),
            "goods" => (Vec3::new(-8.6, 0., 17.3), 1.31, 0.07),
            "skyline" => (Vec3::new(1., 17., -68.), 0., -0.18),
            "trees" => (Vec3::new(16., 5., 26.), -0.85, -0.26),
            "entrance" => (Vec3::new(11.5, 0., 24.6), -0.285, -0.19),
            "temple-entrance" => (temple::OFFSET + Vec3::new(11.5, 0., 24.6), -0.285, -0.19),
            _ => panic!("unknown scenery view"),
        };
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_HARDWARE").is_some() {
        day.office.tutorial_done = true;
        r.done = true;
        day.enter(&mut r);
        walker.pos = Vec3::new(8.53, 3.2, 3.81);
        walker.yaw = -0.045;
        walker.pitch = -0.443;
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_CANOPY").is_some() {
        day.office.tutorial_done = true;
        walker.pos = Vec3::new(-4.4, 3.2, 6.45);
        walker.yaw = -1.96;
        walker.pitch = 0.35;
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_SOUND").is_some() {
        day.office.sound.open = true;
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_DECOR").is_some() {
        decor::check(&mut day, &t);
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_LAND").is_some() {
        day.phase = day::Phase::Management;
        day.office.page = 10;
        day.office.tools.focus = Vec3::new(33., 0., -21.);
        day.office.tools.height = 22.;
        for i in [2, 2, 2, 3] {
            day.office.land.apply(
                Vec2::new(if i == 3 { 28. } else { 37. }, -21.),
                i,
                5.,
                &t,
                None,
            );
        }
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_FLASH").is_some() {
        walker.pos = Vec3::new(7., 1., -14.);
        walker.yaw = 0.;
        walker.pitch = -0.06;
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_TEMPLE_RUN").is_some()
    {
        let plan = course::Plan::preset(1);
        day.office.temple_basis = plan.bake().cost(false);
        day.office.temple = Some(plan);
        day.office.levels[..3].fill(1);
        day.add_rep(1100., false);
        day.temple_ready = true;
        r.done = true;
        day.enter(&mut r);
        walker.pos = temple::OFFSET + Vec3::new(-6., 3.2, 5.);
        if std::env::var_os("CHECK_TEMPLE_SHOP").is_some() {
            day.phase = day::Phase::Management;
            day.office.temple_cost = temple::initial_price();
            day.office.page = 7;
        }
        if std::env::var_os("CHECK_TEMPLE_PREFAB").is_some() {
            day.phase = day::Phase::Management;
            day.office.temple_cost = temple::initial_price();
            day.coins = 1500000;
            day.replace_temple(4);
            day.office.page = 9;
            walker.pos = temple::OFFSET + Vec3::new(0., 46., 12.);
            walker.yaw = 0.;
            walker.pitch = -1.1;
            return;
        }
        walker.yaw = -0.94;
        walker.pitch = -0.05;
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_TEMPLE").is_some() {
        day.phase = day::Phase::Management;
        day.office.page = 6;
        day.coins = 450000;
        day.add_rep(1100., false);
        day.office.levels[..3].fill(1);
        day.edit(editor::Edit::Temple);
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_EDITOR").is_some() {
        day.phase = day::Phase::Management;
        day.office.page = 6;
        day.coins = 300000;
        day.add_rep(1100., false);
        day.edit(editor::Edit::Open);
        if std::env::var_os("CHECK_PARTS").is_some() {
            day.edit(editor::Edit::Mode);
            day.edit(editor::Edit::Panel(Some(1)));
        }
        if std::env::var_os("CHECK_LOOP").is_some() {
            editor::check_loop(&mut day);
        }
    }
    if std::env::var_os("COASTER_SHOT").is_some()
        && let Ok(value) = std::env::var("CHECK_COURSE")
    {
        day.office.prefab = value.parse().unwrap();
        *t = ride::Track::load(day.office.prefab);
    }
    // Exercise the actual management purchase path without writing a save.
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_PURCHASE").is_some() {
        day.phase = day::Phase::Management;
        day.office.page = 6;
        day.coins = 1500000;
        day.add_rep(100., false);
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_OFFICE").is_some() {
        day.phase = day::Phase::Management;
        day.office.page = 1;
        day.recruit();
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_SECOND").is_some() {
        day.office.second = true;
        walker.pos = Vec3::new(-7., 3.2, 4.);
        walker.yaw = 1.1;
        walker.pitch = -0.06;
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_QUEUE").is_some() {
        r.done = true;
        day.enter(&mut r);
        walker.pos = Vec3::new(-9.5, 3.2, 6.);
        walker.yaw = 2.85;
        walker.pitch = -0.35;
        day.selected = Some(0);
        if std::env::var_os("CHECK_WALK").is_some() {
            day.office.tutorial_done = true;
            day.office.staff.push(office::Employee {
                name: "A".into(),
                stars: 1,
                post: 3,
            });
            day.assign(0);
            walker.pos = Vec3::new(-5., 3.2, 5.5);
            walker.yaw = 1.77;
            walker.pitch = -0.17;
        }
        if std::env::var_os("CHECK_BOARDING").is_some() {
            day.selected = None;
            day.office.tutorial_done = true;
            day.mode = day::Boarding::Boarding;
            r.gate = 1.;
            r.gate_target = 1.;
            for (i, g) in day.people.iter_mut().take(6).enumerate() {
                g.seat = i;
                g.place = day::Place::Seated;
            }
            day.selected = Some(day.people[6].group);
            day.assign(3);
            day.selected = None;
            walker.pos = Vec3::new(4., 3.2, 5.);
            walker.yaw = 0.66;
            walker.pitch = -0.15;
            if std::env::var_os("CHECK_CAR").is_some() {
                walker.pos = Vec3::new(4.96, 3.55, 2.05);
                walker.yaw = 0.685;
                walker.pitch = -0.39;
                if std::env::var_os("CHECK_LAMPS").is_some() {
                    day.mode = day::Boarding::Check;
                    day.checked[0] = true;
                    day.checked[1] = true;
                    day.loose = Some(1);
                    r.gate = 0.;
                    r.gate_target = 0.;
                }
            }
        }
        if std::env::var_os("CHECK_PHOTO").is_some() {
            day.selected = None;
            day.mode = day::Boarding::Moving;
            day.people[0].place = day::Place::Seated;
            day.office.buyers = 1;
            r.dispatch();
            r.distance = t.length * 0.514;
        }
        day.office.extra = std::env::var_os("CHECK_EXTRA").is_some();
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_BIKE").is_some() {
        day.office.tutorial_done = true;
        r.dispatch();
        r.distance = t.start + 1.;
        r.speed = 2.5;
        r.pedal = true;
        r.mash = 0.;
    }
    if std::env::var_os("COASTER_SHOT").is_some() && std::env::var_os("CHECK_RIDE").is_some() {
        r.dispatch();
        let target = if t.level == 5 { 78. } else { 50. };
        while r.distance < target {
            r.motor = true;
            r.tick(&t, 1. / 120.);
        }
        r.front = true;
    }
}
