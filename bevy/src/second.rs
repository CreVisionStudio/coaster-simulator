use crate::{
    day::{Day, Phase, Place},
    ride::{Ride, Track, approach},
};
use bevy::prelude::*;
pub const PRICE: i32 = 136000;
#[derive(Default, PartialEq, Eq, Clone, Copy, Debug)]
enum Stop {
    #[default]
    Running,
    Wait,
    Board,
    Check,
    Signal,
    Exit,
}
#[derive(Default, Resource)]
pub struct Second {
    pub distance: f32,
    pub bars: f32,
    pub speed: f32,
    stop: Stop,
    elapsed: f32,
    setup: Option<(u32, usize, bool)>,
}
pub fn gap(extra: bool) -> f32 {
    if extra { 17. } else { 13. }
}
pub fn limit(speed: f32, distance: f32, extra: bool) -> f32 {
    let space = distance - gap(extra);
    if space < 7. {
        speed.min((space * 0.45).max(0.))
    } else {
        speed
    }
}
impl Second {
    fn stop(&mut self, state: Stop) {
        self.stop = state;
        self.elapsed = 0.;
    }
    fn moving(&mut self, t: &Track, r: &Ride, d: &Day, dt: f32, carrying: bool) {
        let x = self.distance;
        let remaining = t.length - x;
        let stop = d.phase == Phase::Open && (carrying || d.elapsed < 360.);
        let mut target = if x < t.start {
            3.2
        } else if x < t.end {
            if r.motor { 2.5 } else { 1.7 }
        } else {
            t.descent(x, r.speed_level)
        };
        if x > t.end {
            target = if stop && remaining < 20. {
                target.min(((remaining - 0.15) * 0.38).max(0.))
            } else {
                t.speed_target(x, target)
            };
        }
        self.speed = limit(
            approach(self.speed, target, dt * 2.6),
            (r.distance - x).rem_euclid(t.length),
            d.office.extra,
        );
        if stop && remaining < 0.4 && self.speed < 0.45 {
            self.distance = 0.;
            self.speed = 0.;
            self.stop(if carrying { Stop::Exit } else { Stop::Wait });
        } else {
            self.distance = (x + self.speed * dt).rem_euclid(t.length);
        }
    }
    fn step(&mut self, t: &Track, r: &mut Ride, d: &mut Day, dt: f32) {
        let key = Some((d.number, t.level, d.office.extra));
        if self.setup != key {
            *self = Self {
                distance: t.length - gap(d.office.extra) - 3.,
                setup: key,
                ..default()
            };
        }
        self.elapsed += dt;
        let carrying = d
            .people
            .iter()
            .any(|g| g.second && g.place == Place::Seated);
        self.bars = approach(
            self.bars,
            if matches!(self.stop, Stop::Check | Stop::Signal)
                || carrying && self.stop == Stop::Running
            {
                1.
            } else {
                0.
            },
            2.2 * dt,
        );
        match self.stop {
            Stop::Running => {
                self.moving(t, r, d, dt, carrying);
                if self.stop == Stop::Exit {
                    d.alight(true, r);
                    r.gate_target = 1.;
                }
            }
            Stop::Exit => {
                if self.elapsed >= 16.
                    || !d
                        .people
                        .iter()
                        .any(|g| g.second && g.place == Place::Exit && g.pos.z > -2.75)
                {
                    r.gate_target = 0.;
                    self.stop(Stop::Wait)
                }
            }
            Stop::Wait => {
                if d.phase == Phase::Open && d.waiting() > 0 {
                    for fast in [true, false] {
                        while let Some(id) = d
                            .people
                            .iter()
                            .find(|g| g.place == Place::Waiting && g.priority == fast)
                            .map(|g| g.group)
                        {
                            d.selected = Some(id);
                            d.assign(0);
                            if d.selected.take().is_some() {
                                break;
                            }
                        }
                    }
                    for g in d.people.iter_mut().filter(|g| g.place == Place::Staged) {
                        g.second = true;
                        g.board(d.office.extra);
                    }
                    r.gate_target = 1.;
                    self.stop(Stop::Board)
                } else if d.phase != Phase::Open
                    || d.elapsed >= 360.
                    || (t.length - r.distance) < 30.
                {
                    self.stop(Stop::Running);
                    self.speed = 0.5;
                }
            }
            Stop::Board => {
                if self.elapsed >= 20. {
                    for g in d
                        .people
                        .iter_mut()
                        .filter(|g| g.second && g.place == Place::Boarding)
                    {
                        g.place = Place::Seated;
                    }
                }
                if !d
                    .people
                    .iter()
                    .any(|g| g.second && g.place == Place::Boarding)
                {
                    r.gate_target = 0.;
                    self.stop(Stop::Check)
                }
            }
            Stop::Check => {
                if self.elapsed >= 0.32 * (d.capacity() + 1) as f32 {
                    self.stop(Stop::Signal)
                }
            }
            Stop::Signal => {
                if self.elapsed >= 0.9 {
                    d.collect(true);
                    self.speed = 0.5;
                    self.stop(Stop::Running)
                }
            }
        }
    }
}
pub fn update(
    mut train: ResMut<Second>,
    t: Res<Track>,
    mut d: ResMut<Day>,
    mut r: ResMut<Ride>,
    time: Res<Time>,
) {
    if d.office.second {
        let dt = time.delta_secs();
        let steps = (dt * 120.).ceil().max(1.) as usize;
        for _ in 0..steps {
            train.step(&t, &mut r, &mut d, dt / steps as f32)
        }
    }
}

#[test]
fn block_spacing_while_primary_is_stopped() {
    let t = Track::default();
    for extra in [false, true] {
        let mut d = Day::default();
        d.office.extra = extra;
        let mut second = Second::default();
        let mut r = Ride::default();
        for _ in 0..4000 {
            second.step(&t, &mut r, &mut d, 1. / 120.);
            assert!(t.length - second.distance >= gap(extra) - 0.001);
        }
    }
}
#[test]
fn own_revenue_and_riders() {
    let mut d = Day::default();
    let mut r = Ride::default();
    r.done = true;
    d.enter(&mut r);
    d.people[0].place = Place::Seated;
    d.people[0].priority = false;
    d.people[1].place = Place::Seated;
    d.people[1].second = true;
    d.people[1].priority = true;
    d.collect(true);
    assert_eq!(d.income, 45);
    d.alight(true, &r);
    assert!(d.people[0].place == Place::Seated);
    assert!(d.people[1].place == Place::Exit);
}

#[test]
fn second_train_boards_dispatches_and_returns() {
    let mut d = Day::default();
    d.office.second = true;
    let mut r = Ride::default();
    r.done = true;
    d.enter(&mut r);
    let t = Track::default();
    let mut train = Second::default();
    // First train has cleared the platform. Hold its position during boarding.
    r.distance = 32.;
    let mut dispatched = false;
    for _ in 0..12000 {
        if train.stop == Stop::Running && d.riders > 0 {
            dispatched = true;
            r.distance = (train.distance + 32.).rem_euclid(t.length);
        }
        d.tick(1. / 120., &mut r);
        train.step(&t, &mut r, &mut d, 1. / 120.);
        if train.stop == Stop::Exit {
            break;
        }
    }
    assert!(dispatched);
    assert_eq!(train.stop, Stop::Exit);
    assert!(d.riders > 0 && d.riders <= 8);
    assert!(d.people.iter().any(|g| g.second && g.place == Place::Exit));
}
