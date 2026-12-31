//! Individual restraint indicators on the primary, duplicate and temple trains.
use crate::{
    day::{Boarding, Day},
    ride::Duplicate,
    second::Second,
    temple::Station,
};
use bevy::prelude::*;

#[derive(Component, Clone, Copy)]
pub struct Lamp(pub usize);

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Open,
    Checked,
    Loose,
}

fn state(day: &Day, physical: usize) -> State {
    let Some(seat) = physical.checked_sub(day.bar_index(0)) else {
        return State::Open;
    };
    if seat >= day.capacity()
        || !day.checked[seat]
        || !matches!(
            day.mode,
            Boarding::Check | Boarding::Signal | Boarding::Dispatch | Boarding::Moving
        )
    {
        State::Open
    } else if day.loose == Some(seat) {
        State::Loose
    } else {
        State::Checked
    }
}

// The lamp dome projects along the local X axis of the car. A single
// linear ramp shared by all states keeps the emitter bright at the pole
// and lets reflected light define the curved rim.
pub fn lens_uv(normal: [f32; 3]) -> [f32; 2] {
    [normal[0].abs().min(1.), 0.5]
}

fn lens_profile() -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let bytes = (0..32)
        .flat_map(|i| {
            let t = i as f32 / 31.;
            let value = (48. + 207. * t * t) as u8;
            [value, value, value, 255]
        })
        .collect();
    let mut image = Image::new(
        Extent3d {
            width: 32,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8Unorm,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = bevy::image::ImageSampler::linear();
    image
}

#[test]
fn lens_preserves_center_and_dims_rim_without_tint() {
    assert_eq!(lens_uv([1., 0., 0.]), [1., 0.5]);
    assert_eq!(lens_uv([0., 1., 0.]), [0., 0.5]);
    let bytes = lens_profile().data.unwrap();
    assert_eq!(bytes.len(), 128);
    assert_eq!(bytes[0], 48);
    assert_eq!(bytes[124], 255);
    let mut previous = 0;
    for pixel in bytes.chunks_exact(4) {
        assert_eq!(pixel, [pixel[0], pixel[0], pixel[0], 255]);
        assert!(pixel[0] >= previous);
        previous = pixel[0];
    }
}

pub fn update(
    day: Res<Day>,
    second: Res<Second>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut palette: Local<Option<[MeshMaterial3d<StandardMaterial>; 3]>>,
    mut lamps: Query<(
        &Lamp,
        Has<Duplicate>,
        Has<Station>,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    if lamps.is_empty() {
        return;
    }
    let colors = palette.get_or_insert_with(|| {
        let profile = images.add(lens_profile());
        [
            Color::srgb(0.85, 0.18, 0.15),
            Color::srgb(0.25, 0.85, 0.35),
            Color::srgb(0.95, 0.62, 0.12),
        ]
        .map(|base_color| {
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color,
                emissive: base_color.to_linear() * 0.9,
                emissive_texture: Some(profile.clone()),
                perceptual_roughness: 0.21,
                ..default()
            }))
        })
    });
    for (lamp, duplicate, temple, mut mat) in &mut lamps {
        let status = if duplicate {
            if second.bars >= 1. {
                State::Checked
            } else {
                State::Open
            }
        } else if temple {
            day.annex
                .as_deref()
                .map_or(State::Open, |d| state(d, lamp.0))
        } else {
            state(&day, lamp.0)
        };
        let target = &colors[status as usize];
        if mat.0 != target.0 {
            *mat = target.clone();
        }
    }
}

#[test]
fn lights_follow_checks_and_physical_car_offsets() {
    let mut day = Day::default();
    day.mode = Boarding::Check;
    day.loose = Some(0);
    assert_eq!(state(&day, 2), State::Open);
    day.checked[0] = true;
    assert_eq!(state(&day, 2), State::Loose);
    assert_eq!(state(&day, 3), State::Open);
    day.loose = None;
    assert_eq!(state(&day, 2), State::Checked);
    assert_eq!(state(&day, 0), State::Open);
    day.office.extra = true;
    assert_eq!(state(&day, 0), State::Checked);
    day.office.extra = false;
    day.sub = true;
    assert_eq!(state(&day, 0), State::Checked);
    day.mode = Boarding::Guide;
    assert_eq!(state(&day, 0), State::Open);
}
