//! Main platform display, aligned with _build_panel in main.gd.
use crate::{
    day::{Boarding, Day, Phase},
    ride::{Ride, State, Track},
};
use bevy::{math::Affine2, prelude::*};

#[derive(Component)]
pub struct Readout;

fn display_index(day: &Day, ride: &Ride, climbing: bool) -> usize {
    // Row order matches tools/console.py, with adjacent Japanese/English cells.
    let row = match (day.phase, ride.state) {
        (Phase::Management | Phase::Summary, _) => 1,
        (Phase::Before, State::Waiting) => 0,
        (_, State::Running) if ride.pedal => 8,
        (_, State::Running) if ride.motor && climbing => 9,
        (_, State::Running) => 7,
        (_, State::Arrived) if day.mode == Boarding::Exit => 11,
        (_, State::Arrived) => 10,
        (_, State::Waiting) => match day.mode {
            Boarding::Guide => 2,
            Boarding::Boarding => 3,
            Boarding::Close => 4,
            Boarding::Check => {
                let count = day.checked[..day.capacity()].iter().filter(|&&v| v).count();
                if day.capacity() == 8 {
                    12 + count
                } else {
                    21 + count
                }
            }
            Boarding::Signal => 5,
            Boarding::Dispatch => 6,
            Boarding::Moving => 7,
            Boarding::Exit => 11,
        },
    };
    2 * row + usize::from(day.office.sound.english)
}

fn tile(index: usize) -> Affine2 {
    let grid = Vec2::new(4., 17.);
    let offset = Vec2::new((index % 4) as f32, (index / 4) as f32);
    Affine2::from_scale_angle_translation(Vec2::ONE / grid, 0., offset / grid)
}

pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let pixels = image::load_from_memory(include_bytes!("console.png")).expect("console atlas");
    let atlas = images.add(Image::from_dynamic(pixels, true, default()));
    let slope = Quat::from_rotation_x(0.42);
    let center = Vec3::new(8.6, 3.2 + 1.14, 2.62) + slope * Vec3::new(0., 0.083, -0.26);
    commands.spawn((
        Readout,
        Mesh3d(meshes.add(Rectangle::new(0.994, 0.281))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(atlas),
            unlit: true,
            uv_transform: tile(0),
            ..default()
        })),
        Transform::from_translation(center)
            .with_rotation(slope * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        bevy::light::NotShadowCaster,
    ));
}

pub fn update(
    day: Res<Day>,
    ride: Res<Ride>,
    track: Res<Track>,
    display: Single<&MeshMaterial3d<StandardMaterial>, With<Readout>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut previous: Local<Option<usize>>,
) {
    let climbing = (track.start..track.end).contains(&ride.distance);
    let index = display_index(&day, &ride, climbing);
    if *previous != Some(index)
        && let Some(mut mat) = materials.get_mut(&display.0)
    {
        mat.uv_transform = tile(index);
        *previous = Some(index);
    }
}

#[test]
fn display_follows_boarding_and_lift_in_both_languages() {
    let mut day = Day::default();
    let mut ride = Ride::default();
    for lang in 0..=1 {
        day.office.sound.english = lang == 1;
        day.phase = Phase::Open;
        ride.state = State::Waiting;
        day.mode = Boarding::Check;
        for extra in [false, true] {
            day.office.extra = extra;
            for count in 0..=day.capacity() {
                day.checked = std::array::from_fn(|i| i < count);
                let index = display_index(&day, &ride, false);
                assert_eq!(index, 2 * (if extra { 21 } else { 12 } + count) + lang);
                assert!(
                    tile(index)
                        .transform_point2(Vec2::ONE)
                        .cmple(Vec2::ONE)
                        .all()
                );
            }
        }
        ride.state = State::Running;
        ride.motor = true;
        assert_eq!(display_index(&day, &ride, true), 18 + lang);
        assert_eq!(display_index(&day, &ride, false), 14 + lang);
        day.phase = Phase::Summary;
        assert_eq!(display_index(&day, &ride, true), 2 + lang);
    }
}
