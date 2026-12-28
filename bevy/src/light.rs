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
pub fn update(
    day: Res<Day>,
    mut prev: Local<Option<(f32, usize)>>,
    mut sky: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun: Single<(&mut DirectionalLight, &mut Transform)>,
    mut fog: Single<&mut DistanceFog>,
) {
    let t = if day.editor.is_some() || day.office.page >= 10 {
        0.5
    } else {
        fraction(&day)
    };
    let w = if day.editor.is_some() || day.office.page >= 10 {
        0
    } else {
        day.office.weather
    };
    if prev.is_some_and(|(f, v)| v == w && (f - t).abs() < 0.0008) {
        return;
    }
    *prev = Some((t, w));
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
    let energy = sample(t, [v(1.04, 0.78, 0.), v(1.16, 0.82, 0.), v(0.94, 0.68, 0.)]);
    sun.0.color = color(v(1., 0.82, 0.62), v(1., 0.95, 0.86), v(1., 0.55, 0.32));
    sun.0.illuminance = 13000. * energy.x * dim;
    ambient.color = color(
        v(0.70, 0.72, 0.76),
        v(0.62, 0.67, 0.72),
        v(0.56, 0.53, 0.64),
    );
    ambient.brightness = 1500. * energy.y * dim.sqrt();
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
    fog.falloff = FogFalloff::Linear {
        start: 12. * dim,
        end: 180. * dim,
    };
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
