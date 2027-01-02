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
    // Cover the baked bulbs with a rounded emissive lens.
    let lens = meshes.add(Sphere::new(0.045).mesh().uv(32, 16));
    for (slot, (x, z, rgb)) in [
        (-0.74, -0.40, [0.85, 0.30, 0.20]),
        (0.74, -0.40, [0.95, 0.70, 0.20]),
        (-0.74, -0.18, [0.95, 0.55, 0.15]),
        (0.74, -0.18, [0.30, 0.90, 0.40]),
    ]
    .into_iter()
    .enumerate()
    {
        let [r, g, b] = rgb;
        let tint = Color::srgb(r, g, b).to_linear();
        let bulb = Vec3::new(8.6, 4.34, 2.62) + slope * Vec3::new(x, 0.098, z);
        commands.spawn((
            Indicator {
                slot,
                lit: false,
                tint,
            },
            Mesh3d(lens.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(r * 0.55, g * 0.55, b * 0.55),
                emissive: tint * 0.12,
                perceptual_roughness: 0.22,
                ..default()
            })),
            Transform::from_translation(bulb).with_scale(Vec3::new(1., 0.73, 1.)),
        ));
    }
    let ring_light = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.85, 0.36),
        emissive: LinearRgba::rgb(3.1, 2., 0.51),
        ..default()
    });
    for (name, x, radius) in [
        ("gate_open", -0.66, 0.095),
        ("gate_close", -0.22, 0.095),
        ("signal", 0.22, 0.11),
        ("dispatch", 0.66, 0.13),
    ] {
        commands.spawn((
            ActiveRing(name),
            Mesh3d(meshes.add(Torus::new(radius - 0.017, radius - 0.007))),
            MeshMaterial3d(ring_light.clone()),
            Transform::from_translation(
                Vec3::new(8.6, 4.34, 2.62) + slope * Vec3::new(x, 0.133, 0.17),
            )
            .with_rotation(slope),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
        ));
    }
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

// Indicators in the same order as _update_panel_visuals in main.gd.
#[derive(Component)]
pub struct Indicator {
    slot: usize,
    lit: bool,
    tint: LinearRgba,
}

fn indicator_state(day: &Day, ride: &Ride, flash: bool) -> [bool; 4] {
    let waiting = day.phase == Phase::Open && ride.state == State::Waiting;
    let ready = waiting && day.mode == Boarding::Dispatch;
    [
        ride.gate_target > 0.5,
        day.checked[..day.capacity()].iter().all(|&checked| checked),
        ready || (waiting && day.mode == Boarding::Signal && flash),
        ready && flash,
    ]
}

pub fn indicators(
    day: Res<Day>,
    ride: Res<Ride>,
    time: Res<Time<Real>>,
    mut rings: Query<(&ActiveRing, &mut Visibility)>,
    mut lamps: Query<(&mut Indicator, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let active = available(&day, &ride);
    for (ring, mut visibility) in &mut rings {
        let next = if ring.0 == active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != next {
            *visibility = next;
        }
    }
    let state = indicator_state(&day, &ride, time.elapsed().as_millis() % 900 < 450);
    for (mut lamp, material) in &mut lamps {
        let lit = state[lamp.slot];
        if lit != lamp.lit
            && let Some(mut mat) = materials.get_mut(&material.0)
        {
            lamp.lit = lit;
            mat.emissive = lamp.tint
                * if lit {
                    [1.2, 1.2, 1.3, 1.4][lamp.slot]
                } else {
                    0.12
                };
        }
    }
}

#[test]
fn console_lights_follow_the_signal_interlock_and_active_restraints() {
    let mut day = Day::default();
    let mut ride = Ride::default();
    day.phase = Phase::Open;
    day.mode = Boarding::Signal;
    day.checked[..8].fill(true);
    assert_eq!(
        indicator_state(&day, &ride, true),
        [false, true, true, false]
    );
    assert_eq!(
        indicator_state(&day, &ride, false),
        [false, true, false, false]
    );
    day.office.extra = true;
    assert!(!indicator_state(&day, &ride, true)[1]);
    day.checked.fill(true);
    day.panel("signal", &mut ride);
    assert_eq!(
        indicator_state(&day, &ride, false),
        [false, true, true, false]
    );
    assert_eq!(
        indicator_state(&day, &ride, true),
        [false, true, true, true]
    );
    ride.state = State::Running;
    assert_eq!(
        indicator_state(&day, &ride, true),
        [false, true, false, false]
    );
    ride.gate_target = 1.;
    assert!(indicator_state(&day, &ride, false)[0]);
}

#[derive(Component)]
pub struct ActiveRing(&'static str);

pub fn available(day: &Day, ride: &Ride) -> &'static str {
    match (day.phase, ride.state, day.mode) {
        (Phase::Before, State::Waiting, _) if !ride.done => "dispatch",
        (Phase::Before, State::Arrived, _) if !ride.done => "gate_open",
        (Phase::Open, State::Arrived, Boarding::Moving) => "gate_open",
        (Phase::Open, State::Waiting, Boarding::Guide)
            if day.staged() > 0 && day.selected.is_none() =>
        {
            "gate_open"
        }
        (Phase::Open, State::Waiting, Boarding::Close) => "gate_close",
        (Phase::Open, State::Waiting, Boarding::Signal) => "signal",
        (Phase::Open, State::Waiting, Boarding::Dispatch) => "dispatch",
        _ => "",
    }
}

#[test]
fn controls_follow_the_dispatch_sequence() {
    let mut day = Day::default();
    let mut r = Ride::default();
    assert_eq!(available(&day, &r), "dispatch");
    r.done = true;
    assert_eq!(available(&day, &r), "");
    day.phase = Phase::Open;
    for (mode, button) in [
        (Boarding::Guide, ""),
        (Boarding::Close, "gate_close"),
        (Boarding::Check, ""),
        (Boarding::Signal, "signal"),
        (Boarding::Dispatch, "dispatch"),
    ] {
        day.mode = mode;
        assert_eq!(available(&day, &r), button);
    }
    day.mode = Boarding::Moving;
    r.state = State::Arrived;
    assert_eq!(available(&day, &r), "gate_open");
    day.mode = Boarding::Exit;
    assert_eq!(available(&day, &r), "");
    assert_eq!(display_index(&day, &r, false), 22);
}
