//! The second coaster has its own station, course and train.
use crate::{
    course::Plan,
    day::Day,
    ride::{Ride, Track},
};
use bevy::prelude::*;
pub const OFFSET: Vec3 = Vec3::new(56., 0., -20.);
pub const ASSET: &str = "data/park6.bin";
#[derive(Component)]
pub struct Station(pub usize);
#[derive(Component)]
pub struct TempleRails;
#[derive(Resource, Default)]
pub struct Temple {
    number: u32,
    timer: f32,
    pub track: Option<Track>,
    pub ride: Ride,
}
pub fn initial_price() -> i32 {
    static QUOTE: std::sync::OnceLock<i32> = std::sync::OnceLock::new();
    *QUOTE.get_or_init(|| Plan::preset(1).bake().cost(false) + 76500)
}
pub fn rebuild(
    mut courses: ResMut<crate::park::CourseCache>,
    d: Res<Day>,
    mut site: ResMut<Temple>,
    mut last: Local<(usize, Option<Plan>, usize)>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    rails: Query<Entity, With<TempleRails>>,
    station: Query<Entity, With<Station>>,
) {
    let design = d
        .editor
        .as_ref()
        .filter(|e| e.temple)
        .map(|e| &e.plan)
        .or(d.office.temple.as_ref());
    let level = if d.editor.as_ref().is_some_and(|e| e.temple) {
        0
    } else {
        d.office.temple_prefab
    };
    let theme = d.office.decor.themes[1];
    if last.2 == theme && last.0 == level && last.1.as_ref() == design {
        return;
    }
    for e in &rails {
        commands.entity(e).despawn();
    }
    *last = (level, design.cloned(), theme);
    let Some(plan) = design else {
        for e in &station {
            commands.entity(e).despawn();
        }
        *site = Temple::default();
        return;
    };
    if site.track.is_none() {
        crate::park::load(
            &mut courses,
            ASSET,
            crate::park::Layer::Station,
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut images,
        );
    }
    site.ride = Ride::default();
    if level > 0 {
        site.track = Some(Track::temple(level));
        let rails = crate::rails::upload(
            crate::rails::sections(site.track.as_ref().unwrap(), theme),
            theme,
            &mut meshes,
            &mut materials,
            &mut images,
        );
        for mesh in rails.sections {
            commands.spawn((
                TempleRails,
                Transform::from_translation(OFFSET),
                mesh,
                rails.paint.clone(),
            ));
        }
        crate::park::load_secondary(
            level,
            &mut courses,
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut images,
        );
        return;
    }
    if site.track.as_ref().is_none_or(|t| t.level != 1) {
        site.track = Some(Track::temple(1));
    }
    let track = site.track.as_mut().unwrap();
    track.install(plan.bake());
    let rails = crate::rails::upload(
        crate::rails::sections(track, theme),
        theme,
        &mut meshes,
        &mut materials,
        &mut images,
    );
    for mesh in rails.sections {
        commands.spawn((
            TempleRails,
            Transform::from_translation(OFFSET),
            mesh,
            rails.paint.clone(),
        ));
    }
    commands.spawn((
        TempleRails,
        Transform::from_translation(OFFSET),
        Mesh3d(meshes.add(crate::course::mesh(track, plan.steel, theme))),
        MeshMaterial3d(materials.add(StandardMaterial {
            metallic: if plan.steel { 0.55 } else { 0.15 },
            perceptual_roughness: 0.48,
            cull_mode: None,
            ..default()
        })),
    ));
}
pub fn animate(site: Res<Temple>, mut parts: Query<(&Station, &mut Transform)>) {
    if let Some(t) = &site.track {
        let r = &site.ride;
        for (part, mut xf) in &mut parts {
            if part.0 > 0 {
                *xf = t.temple_part(part.0, r.distance, r.gate, &r.bars)
            }
        }
    }
}

use crate::{
    day::{Boarding, Phase, Place},
    ride::{State, approach},
};
impl Temple {
    pub(crate) fn step(&mut self, d: &mut Day, dt: f32) {
        let Some(track) = self.track.as_ref() else {
            return;
        };
        if d.office.temple.is_none() || d.editor.is_some() {
            return;
        }
        let r = &mut self.ride;
        if self.number != d.number && d.phase == Phase::Before {
            self.number = d.number;
            *r = Ride::default();
            r.dispatch();
            d.temple_ready = false;
        }
        if !matches!(d.phase, Phase::Before | Phase::Open) {
            return;
        }
        r.gate = approach(r.gate, r.gate_target, 1.4 * dt);
        if r.state == State::Running {
            let x = r.distance;
            let left = track.length - x;
            let target = if x < track.start {
                3.2
            } else if x < track.end {
                2.6
            } else if left < 20. {
                track
                    .descent(x, d.office.levels[4])
                    .min(((left - 0.15) * 0.38).max(0.))
            } else {
                track.speed_target(x, track.descent(x, d.office.levels[4]))
            };
            r.speed = approach(r.speed, target, 2.6 * dt);
            r.distance += r.speed * dt;
            if left < 0.4 && r.speed < 0.45 {
                r.distance = 0.;
                r.speed = 0.;
                if d.phase == Phase::Before {
                    r.state = State::Waiting;
                    d.temple_ready = true
                } else {
                    r.state = State::Arrived;
                }
            }
        }
        let Some(a) = d.annex.as_mut() else { return };
        let before = (a.income, a.riders, a.satisfied);
        a.elapsed += dt;
        a.advance_line(dt, r);
        self.timer += dt;
        match a.mode {
            Boarding::Guide if a.waiting() > 0 => {
                for fast in [true, false] {
                    while let Some(id) = a
                        .people
                        .iter()
                        .find(|g| g.place == Place::Waiting && g.priority == fast)
                        .map(|g| g.group)
                    {
                        a.selected = Some(id);
                        a.assign(0);
                        if a.selected.take().is_some() {
                            break;
                        }
                    }
                }
                a.panel("gate_open", r);
                self.timer = 0.;
            }
            Boarding::Boarding if self.timer > 24. => {
                for g in a.people.iter_mut().filter(|g| g.place == Place::Boarding) {
                    g.place = Place::Seated;
                }
            }
            Boarding::Close => {
                a.panel("gate_close", r);
                a.office.auto = 0.32;
            }
            Boarding::Check | Boarding::Signal | Boarding::Dispatch => a.manage(r, dt),
            Boarding::Moving if r.state == State::Arrived => {
                a.panel("gate_open", r);
                self.timer = 0.;
            }
            Boarding::Exit => {
                if self.timer > 20. {
                    a.mode = Boarding::Guide;
                    r.state = State::Waiting;
                }
            }
            Boarding::Guide => r.gate_target = 0.,
            _ => {}
        }
        let earned = a.income - before.0;
        d.coins += earned;
        d.income += earned;
        d.riders += a.riders - before.1;
        d.satisfied += a.satisfied - before.2;
    }
}
#[test]
fn separate_test_boarding_safety_fares_and_return() {
    let mut d = Day::default();
    let mut primary = Ride::default();
    primary.done = true;
    d.office.temple = Some(Plan::preset(1));
    d.office.levels[..3].fill(1);
    let mut site = Temple {
        track: Some(Track::temple(1)),
        ..default()
    };
    d.enter(&mut primary);
    assert_eq!(d.phase, Phase::Before);
    for _ in 0..12000 {
        site.step(&mut d, 1. / 120.);
        if d.temple_ready {
            break;
        }
    }
    assert!(d.temple_ready);
    d.enter(&mut primary);
    assert_eq!(d.phase, Phase::Open);
    assert_eq!(d.visitors(), 12);
    let start = d.coins;
    let mut boarded = false;
    for _ in 0..18000 {
        site.step(&mut d, 1. / 120.);
        let a = d.annex.as_ref().unwrap();
        if a.mode == Boarding::Moving {
            boarded = true;
            assert!(a.checked[..8].iter().all(|v| *v));
        }
        if a.mode == Boarding::Exit {
            break;
        }
    }
    let a = d.annex.as_ref().unwrap();
    assert!(boarded && a.riders > 0 && a.riders <= 8);
    assert_eq!(a.mode, Boarding::Exit);
    assert_eq!(a.income, d.coins - start);
    assert_eq!(d.riders, a.riders);
    assert_eq!(d.income, a.income);
    assert!(d.satisfied > 0.);
}
