//! Camera-centred sky. Noise is evaluated in world directions, so adjacent
//! cube faces agree. Use Bevy's ordinary skybox pass and a single texture.
use bevy::{
    asset::RenderAssetUsages,
    light::Skybox,
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
    tasks::{AsyncComputeTaskPool, Task},
};

const SIZE: u32 = 256;

pub(crate) fn direction(face: u32, u: f32, v: f32) -> Vec3 {
    let p = match face {
        0 => Vec3::new(1., -v, -u),
        1 => Vec3::new(-1., -v, u),
        2 => Vec3::new(u, 1., v),
        3 => Vec3::new(u, -1., -v),
        4 => Vec3::new(u, -v, 1.),
        _ => Vec3::new(-u, -v, -1.),
    };
    p.normalize()
}

fn noise(p: Vec2) -> (f32, Vec2) {
    let cell = p.floor();
    let f = p - cell;
    let w = f * f * (3. - 2. * f);
    let sample = |x: i32, y: i32| {
        let mut k = ((cell.x as i32 + x) as u32).wrapping_mul(0x9e3779b1)
            ^ ((cell.y as i32 + y) as u32).wrapping_mul(0x85ebca77);
        k = (k ^ (k >> 16)).wrapping_mul(0x7feb352d);
        k = (k ^ (k >> 15)).wrapping_mul(0x846ca68b);
        (k ^ (k >> 16)) as f32 / u32::MAX as f32
    };
    let (a, b, c, d) = (sample(0, 0), sample(1, 0), sample(0, 1), sample(1, 1));
    let lower = a.lerp(b, w.x);
    let upper = c.lerp(d, w.x);
    let slope = Vec2::new((b - a).lerp(d - c, w.y), upper - lower) * 6. * f * (Vec2::ONE - f);
    (lower.lerp(upper, w.y), slope)
}

fn cloud(mut p: Vec2) -> (f32, Vec2) {
    // Only the coarse octave shapes the sun-facing lobes. Fine noise
    // contributes density without making lighting sparkle as clouds move.
    let (base, slope) = noise(p);
    let mut value = base * 0.52;
    let mut weight = 0.52;
    for _ in 1..6 {
        p = Vec2::new(1.62 * p.x - 1.21 * p.y, 1.21 * p.x + 1.62 * p.y) + 17.;
        weight *= 0.5;
        value += weight * noise(p).0;
    }
    (value, slope)
}

#[derive(Clone, Copy)]
struct Sky {
    horizon: Vec3,
    sun: Vec3,
    sunlight: Vec3,
    grey: f32,
    time: f32,
}
impl Sky {
    fn color(self, d: Vec3) -> Vec3 {
        let h = d.y.max(0.);
        let zenith = Vec3::new(0.055, 0.23, 0.52).lerp(Vec3::new(0.34, 0.41, 0.50), self.grey);
        let depth = 1. - (-3.6 * h).exp();
        let gradient = self.horizon.lerp(zenith, depth);
        if h <= 0. {
            return gradient;
        }
        let proximity = (d.dot(self.sun) - 1.).min(0.);
        // Match direct illumination and fade the halo into the fog horizon.
        let horizon = (h / 0.12).min(1.);
        let warm = self.sunlight * (horizon * horizon * (3. - 2. * horizon));
        let glow = warm
            * (1. - self.grey)
            * (0.38 * (proximity * 5.).exp() + 0.58 * (proximity * 145.).exp());
        let p = Vec2::new(d.x, d.z) * 2.1 / (h + 0.07) + Vec2::new(0.9, -0.3) * self.time;
        let (density, slope) = cloud(p);
        let cover = ((density - 0.54 + self.grey * 0.31) * 6.).clamp(0., 1.);
        let opacity = cover * cover * (3. - 2. * cover) * (h * 7.).min(1.);
        let facing = -slope.dot(self.sun.xz()).clamp(-1., 1.);
        let relief = facing * (1. - self.grey) * 0.23;
        let rim = 0.65 + 0.35 * (1. - cover) + relief;
        let cloud_color =
            (self.horizon.lerp(Vec3::ONE, 0.53) * rim + glow * 0.42) * (1. - 0.42 * self.grey);
        distant_ridges(
            d,
            self.sun,
            self.grey,
            self.horizon,
            (gradient + glow).lerp(cloud_color, opacity),
        )
    }

    fn image(self) -> Image {
        let mut pixels = Vec::with_capacity((SIZE * SIZE * 24) as usize);
        let coord = |i: u32| (2. * i as f32 + 1.) / SIZE as f32 - 1.;
        for face in 0..6 {
            for y in 0..SIZE {
                for x in 0..SIZE {
                    let color = self.color(direction(face, coord(x), coord(y)));
                    pixels.extend(color.to_array().map(|v| (v * 255.).round() as u8));
                    pixels.push(255);
                }
            }
        }
        let mut image = Image::new_uninit(
            Extent3d {
                width: SIZE,
                height: SIZE,
                depth_or_array_layers: 6,
            },
            TextureDimension::D2,
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::Cube),
            ..default()
        });
        image.data = Some(pixels);
        image
    }
}

#[derive(Default)]
pub struct SkyState {
    pending: Option<Task<Image>>,
    last: Option<(f32, usize)>,
}

pub fn update(
    day: Res<crate::day::Day>,
    fog: Single<&DistanceFog>,
    sun: Single<(&Transform, &DirectionalLight)>,
    mut sky: Single<&mut Skybox>,
    mut state: Local<SkyState>,
    mut images: ResMut<Assets<Image>>,
) {
    if let Some(task) = state.pending.as_mut() {
        if !task.is_finished() {
            return;
        }
        let image = bevy::tasks::block_on(state.pending.take().unwrap());
        sky.image = Some(images.add(image));
    }
    let (time, weather) = crate::light::conditions(&day);
    if state
        .last
        .is_some_and(|(t, w)| w == weather && (t - time).abs() < 0.006)
    {
        return;
    }
    let params = Sky {
        time,
        grey: [0., 0.55, 0.78][weather],
        horizon: fog.color.to_linear().to_vec3(),
        sun: *sun.0.back(),
        sunlight: sun.1.color.to_linear().to_vec3(),
    };
    state.last = Some((time, weather));
    state.pending = Some(AsyncComputeTaskPool::get().spawn(async move { params.image() }));
}

#[test]
fn faces_match_at_edges_and_poles() {
    for i in -10..=10 {
        let t = i as f32 * 0.1;
        assert_eq!(direction(0, -1., t), direction(4, 1., t));
        assert_eq!(direction(4, t, -1.), direction(2, t, 1.));
        assert_eq!(direction(0, 1., t), direction(5, -1., t));
    }
}

#[test]
fn cloud_slope_matches_density_gradient_across_cells() {
    for p in [
        Vec2::new(-2.4, 3.7),
        Vec2::new(1., -0.41),
        Vec2::new(0.3, 0.),
    ] {
        let (_, slope) = noise(p);
        for axis in [Vec2::X, Vec2::Y] {
            let delta = axis * 0.001;
            let measured = (noise(p + delta).0 - noise(p - delta).0) / 0.002;
            assert!((slope.dot(axis) - measured).abs() < 0.005);
        }
    }
}

#[test]
fn haze_matches_the_horizon_even_towards_the_sun() {
    let sky = Sky {
        horizon: Vec3::splat(0.5),
        sun: Vec3::X,
        sunlight: Vec3::new(1., 0.6, 0.3),
        time: 0.,
        grey: 0.,
    };
    assert_eq!(sky.color(Vec3::X), sky.horizon);
    let above = (Vec3::X + Vec3::Y * 0.0001).normalize();
    assert!(sky.color(above).distance(sky.horizon) < 0.002);
}

// Sample a closed ring in world space. Profiles stay stationary as clouds
// move, and both sides of a cubemap seam use the same horizontal vector.
fn distant_ridges(d: Vec3, sun: Vec3, grey: f32, haze: Vec3, sky: Vec3) -> Vec3 {
    let h = d.y;
    if !(0.0..0.26).contains(&h) {
        return sky;
    }
    let axis = d.xz().normalize_or_zero();
    let tangent = Vec2::new(-axis.y, axis.x);
    let mut result = sky;
    for (scale, offset, level, opacity, shade) in [
        (4.1, 11., 0.145, 0.33, Vec3::new(0.31, 0.39, 0.52)),
        (6.2, 33., 0.085, 0.49, Vec3::new(0.16, 0.29, 0.32)),
    ] {
        let p = axis * scale + offset;
        let (broad, slope) = noise(p);
        let middle = noise(p * 3.73).0;
        let rough = noise(p * 11.81).0;
        let ridge = level + 0.122 * (broad - 0.5) + 0.041 * (middle - 0.5) + 0.017 * (rough - 0.5);
        let coverage = ((ridge - h) * 128. + 0.5).clamp(0., 1.);
        let facing = (-slope.dot(tangent) * sun.xz().dot(tangent)).clamp(-1., 1.);
        let light = 1. + 0.26 * facing * (1. - grey) + 0.09 * (middle - 0.5);
        let distance = (h / 0.055).min(1.);
        let tint = shade * light * haze;
        result = result.lerp(tint, coverage * opacity * distance * (1. - grey * 0.68));
    }
    result
}

#[test]
fn distant_ridges_keep_seams_and_fade_in_overcast_light() {
    let haze = Vec3::splat(0.7);
    let sample = |d, w| distant_ridges(d, Vec3::Z, w, haze, haze);
    for t in [-0.2, -0.1, -0.05, 0.] {
        assert_eq!(
            sample(direction(0, -1., t), 0.),
            sample(direction(4, 1., t), 0.)
        );
    }
    let d = Vec3::new(1., 0.05, 0.).normalize();
    assert!(sample(d, 0.).distance(haze) > sample(d, 0.78).distance(haze));
    assert_eq!(sample(Vec3::Y, 0.), haze);
    assert_eq!(sample(Vec3::X, 0.), haze);
}
