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

pub fn update(
    day: Res<Day>,
    second: Res<Second>,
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
        [
            Color::srgb(0.85, 0.18, 0.15),
            Color::srgb(0.25, 0.85, 0.35),
            Color::srgb(0.95, 0.62, 0.12),
        ]
        .map(|base_color| {
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color,
                emissive: base_color.to_linear() * 0.9,
                perceptual_roughness: 0.28,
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
