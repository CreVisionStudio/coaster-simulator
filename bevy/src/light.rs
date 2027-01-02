use crate::day::{Day, Phase};
use bevy::prelude::*;

pub fn date(day: u32) -> (usize, u32) {
    let mut offset = ((day - 1) % 365 + 90) % 365;
    for (month, len) in [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        .into_iter()
        .enumerate()
    {
        if offset < len {
            return (month + 1, offset + 1);
        }
        offset -= len;
    }
    unreachable!()
}

pub fn fraction(day: &Day) -> f32 {
    match day.phase {
        Phase::Before => 0.,
        Phase::Open => (day.elapsed / 360.).clamp(0., 1.),
        _ => 1.,
    }
}

// Original morning, noon and evening keys, smoothed in sRGB space.
fn sample(t: f32, keys: [Vec3; 3]) -> Vec3 {
    let i = usize::from(t >= 0.5);
    let f = t * 2. - i as f32;
    keys[i].lerp(keys[i + 1], f * f * (3. - 2. * f))
}
pub fn conditions(day: &Day) -> (f32, usize) {
    if day.editor.is_some() || day.office.page >= 10 {
        (0.5, 0)
    } else {
        (fraction(day), day.office.weather)
    }
}

pub fn update(
    day: Res<Day>,
    mut prev: Local<Option<(f32, usize)>>,
    mut sky: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun: Single<(&mut DirectionalLight, &mut Transform)>,
    mut probe: Single<&mut EnvironmentMapLight>,
    mut fog: Single<&mut DistanceFog>,
    mut pendants: Query<&mut SpotLight, With<PlatformLamp>>,
) {
    let (t, w) = conditions(&day);
    if prev.is_some_and(|(f, v)| v == w && (f - t).abs() < 0.0008) {
        return;
    }
    *prev = Some((t, w));
    for mut lamp in &mut pendants {
        lamp.intensity = pendant_intensity(t, w);
    }
    let grey = [0., 0.55, 0.78][w];
    let dim = [1., 0.72, 0.5][w];
    let color = |a, b, c| {
        let v = sample(t, [a, b, c]).lerp(Vec3::new(0.62, 0.66, 0.70), grey);
        Color::srgb(v.x, v.y, v.z)
    };
    let v = Vec3::new;
    let pos = sample(
        t,
        [v(0.85, 24., 0.45), v(0., 58., 0.78), v(-0.95, 11., 0.42)],
    );
    let dir = v(pos.x, 0., pos.z).normalize() + Vec3::Y * pos.y.to_radians().tan();
    sun.1.look_to(-dir, Vec3::Y);
    // Align the warm horizon in the reflection probe with the sun.
    // Keep the vertical axis fixed so ground reflections stay below it.
    probe.rotation = horizon_rotation(dir);
    let energy = sample(t, [v(1.04, 0.78, 0.), v(1.16, 0.82, 0.), v(0.94, 0.68, 0.)]);
    sun.0.color = color(v(1., 0.82, 0.62), v(1., 0.95, 0.86), v(1., 0.55, 0.32));
    sun.0.illuminance = 14600. * energy.x * dim;
    ambient.color = color(
        v(0.70, 0.72, 0.76),
        v(0.62, 0.67, 0.72),
        v(0.56, 0.53, 0.64),
    );
    // Preserve cool skylight in the shadows and soften contrast under clouds.
    ambient.brightness = (1230. + grey * 380.) * energy.y * dim.sqrt();
    probe.intensity = 1800. * energy.y * dim.sqrt();
    sky.0 = color(
        v(0.88, 0.78, 0.68),
        v(0.62, 0.76, 0.88),
        v(0.67, 0.47, 0.51),
    );
    fog.color = color(
        v(0.81, 0.81, 0.79),
        v(0.66, 0.76, 0.84),
        v(0.92, 0.58, 0.42),
    );
    let (start, end) = visibility_range(w);
    fog.falloff = FogFalloff::Linear { start, end };
}

fn visibility_range(weather: usize) -> (f32, f32) {
    match weather {
        0 => (30., 330.),
        1 => (18. * 0.72, 215. * 0.72),
        _ => (9., 107.5),
    }
}

#[test]
fn clear_station_keeps_contrast_without_changing_bad_weather() {
    assert_eq!(visibility_range(1), (18. * 0.72, 215. * 0.72));
    assert_eq!(visibility_range(2), (9., 107.5));
    let (start, end) = visibility_range(0);
    assert!(start >= 30. && end < 700. && end > start);
    assert!((60. - start) / (end - start) <= 0.11);
}

#[test]
fn calendar() {
    assert_eq!(date(1), (4, 1));
    assert_eq!(date(276), (1, 1));
    assert_eq!(date(366), (4, 1));
}
#[test]
fn solar_keys() {
    for (i, key) in Vec3::AXES.into_iter().enumerate() {
        assert_eq!(sample(i as f32 * 0.5, Vec3::AXES), key);
    }
}

fn horizon_rotation(dir: Vec3) -> Quat {
    Quat::from_rotation_y((-dir.z).atan2(dir.x))
}

#[test]
fn warm_horizon_tracks_sun_without_tilting() {
    for dir in [Vec3::new(0.85, 1., 0.45), Vec3::new(-0.95, 0.3, 0.42)] {
        let rotation = horizon_rotation(dir);
        assert!((rotation * Vec3::X).distance(dir.with_y(0.).normalize()) < 1e-5);
        assert!((rotation * Vec3::Y).distance(Vec3::Y) < 1e-5);
    }
}

// Small analytical sky probe. The horizon widens at rougher mip levels.
// Keep direct sunlight in the shadowed directional light only.
fn sky_cube(size: u32, diffuse: bool) -> Image {
    use bevy::{
        asset::RenderAssetUsages,
        render::render_resource::{
            Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
        },
    };
    let levels = size.ilog2() + 1;
    let mut pixels = Vec::with_capacity(8 * (4 * size * size - 1) as usize);
    for face in 0..6 {
        for mip in 0..levels {
            let width = size >> mip;
            let blur = if diffuse {
                1.0
            } else {
                mip as f32 / (levels - 1) as f32
            };
            for y in 0..width {
                for x in 0..width {
                    let coord = |i: u32| (2. * i as f32 + 1.) / width as f32 - 1.;
                    let (u, v) = (coord(x), coord(y));
                    let dir = crate::sky::direction(face, u, v);
                    let h = dir.y;
                    let horizon = 0.04 + blur * blur;
                    let sky = ((h - 0.09) / horizon * 0.5 + 0.5).clamp(0., 1.);
                    let ground = Vec3::new(0.16, 0.112, 0.078);
                    let zenith = Vec3::new(0.40, 0.64, 0.98);
                    // Mirror the skybox gradient on polished surfaces while
                    // keeping the diffuse irradiance unchanged.
                    let depth = (1. - blur) * (1. - (-3.6 * h.max(0.)).exp());
                    let upper = zenith.lerp(Vec3::new(0.12, 0.32, 0.62), depth);
                    let mut c = ground.lerp(upper, sky);
                    // The +X side faces the sun. Fade only the warm
                    // horizon glow on the cooler, opposite side of the sky.
                    let toward_sun = dir.x;
                    c += Vec3::new(0.55, 0.34, 0.16)
                        * (0.6 + 0.4 * toward_sun)
                        * (1. - blur)
                        * (-(h - 0.19).powi(2) / (0.005 + horizon * horizon)).exp();
                    // A strip of reflected vegetation on the lower horizon.
                    // Fade fine detail as roughness increases.
                    let azimuth = dir.z.atan2(dir.x);
                    let crown = 0.04 + 0.036 * (7. * azimuth).sin() + 0.022 * (19. * azimuth).cos();
                    let band = 0.032 + blur * 0.25;
                    let canopy = (-(h - crown).powi(2) / (band * band)).exp();
                    c = c.lerp(Vec3::new(0.062, 0.105, 0.046), canopy * 0.86 * (1. - blur));
                    if diffuse {
                        c *= 0.21;
                    }
                    pixels.extend(c.to_array().map(|n| (255. * n) as u8));
                    pixels.push(255);
                }
            }
        }
    }
    let mut map = Image::new_uninit(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    map.texture_descriptor.mip_level_count = levels;
    map.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    map.data = Some(pixels);
    map
}

pub fn reflections(images: &mut Assets<Image>) -> EnvironmentMapLight {
    EnvironmentMapLight {
        diffuse_map: images.add(sky_cube(8, true)),
        specular_map: images.add(sky_cube(64, false)),
        intensity: 1450.,
        ..default()
    }
}

#[test]
fn probe_has_six_complete_mip_chains() {
    let sky = sky_cube(64, false);
    assert_eq!(sky.texture_descriptor.mip_level_count, 7);
    assert_eq!(
        sky.data.unwrap().len(),
        6 * 4 * (4096 + 1024 + 256 + 64 + 16 + 4 + 1)
    );
}

// Match the four brass pendants in main.gd. Aim under the canopy so
// the seat backs and faces pick up warm fill without lifting the sky.
#[derive(Component)]
pub struct PlatformLamp;

// Keep some warm fill under the canopy at noon. Ease it up as
// daylight fades, including overcast and rainy afternoons.
fn pendant_intensity(t: f32, weather: usize) -> f32 {
    let daylight = sample(t, [Vec3::splat(0.42), Vec3::ONE, Vec3::ZERO]).x;
    420_000. - 190_000. * daylight * [1., 0.62, 0.36][weather]
}

#[test]
fn platform_fill_tracks_daylight() {
    assert!(pendant_intensity(0., 0) > pendant_intensity(0.5, 0));
    for w in 0..2 {
        assert!(pendant_intensity(0.5, w) < pendant_intensity(0.5, w + 1));
        assert_eq!(pendant_intensity(1., w), pendant_intensity(1., w + 1));
    }
}

fn platform_pendant(x: f32) -> (SpotLight, Transform) {
    let source = Vec3::new(x, 3.2 + 3.66, 5.2);
    (
        SpotLight {
            color: Color::srgb(1., 0.86, 0.72),
            intensity: 340_000.,
            radius: 0.085,
            range: 8.5,
            inner_angle: 0.52,
            outer_angle: 1.04,
            ..default()
        },
        Transform::from_translation(source).looking_at(Vec3::new(x, 4.1, 1.9), Vec3::Y),
    )
}

pub fn platform_lights(mut commands: Commands) {
    for x in [-8., -2.7, 2.7, 8.] {
        commands.spawn((PlatformLamp, platform_pendant(x)));
    }
}

#[test]
fn pendant_beams_cover_train_but_stop_short_of_exit() {
    let (light, pose) = platform_pendant(2.7);
    for x in [1.2, 3.6] {
        let delta = Vec3::new(x, 4.8, 0.) - pose.translation;
        assert!(delta.length() < light.range);
        assert!(pose.forward().dot(delta.normalize()) > light.inner_angle.cos());
    }
    assert!(pose.translation.distance(Vec3::new(2.7, 3.2, -3.1)) > light.range);
}
// The eight aisle shades in tools/station.inc sit 3.36 m above the platform.
// Sink the top half of each opal lens behind the porcelain rim.
pub fn aisle_lenses(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let lens = meshes.add(Sphere::new(1.).mesh().uv(48, 24));
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.89, 0.72),
        emissive: LinearRgba::rgb(1.15, 0.79, 0.4),
        perceptual_roughness: 0.29,
        ..default()
    });
    for i in 0..8 {
        commands.spawn((
            Mesh3d(lens.clone()),
            MeshMaterial3d(glass.clone()),
            Transform::from_xyz(-10.4 + i as f32 * 3.2, 3.2 + 3.36 - 0.095, 5.1)
                .with_scale(Vec3::new(0.217, 0.087, 0.217)),
        ));
    }
}
