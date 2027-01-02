pub(crate) mod articulation;
use crate::{park::Part, walk::Walker};
use articulation::Spacing;
use bevy::prelude::*;
use std::fs;
pub const OFFSETS: [f32; 6] = [6., 3.6, 1.2, -1.2, -3.6, -6.];
#[derive(Resource)]
pub struct Track {
    pub top: f32,
    pub level: usize,
    pub length: f32,
    pub start: f32,
    pub end: f32,
    zones: Vec<Zone>,
    pub spans: Vec<crate::elements::Span>,
    spacing: Spacing,
    frames: Vec<(Vec3, Quat)>,
    parts: Vec<Joint>,
    pub(crate) buttons: Vec<(String, Vec3)>,
}
struct Zone {
    pub start: f32,
    pub end: f32,
    limit: f32,
    splash: bool,
}
impl Zone {
    fn contains(&self, d: f32) -> bool {
        if self.start <= self.end {
            d >= self.start && d <= self.end
        } else {
            d >= self.start || d <= self.end
        }
    }
}
enum Joint {
    Park,
    Car(usize),
    Bar(usize, Vec3),
    Gate(f32, Vec3, bool),
    Layout(bool),
    Motor,
    Crank(Vec3),
    Drum(Vec3),
    Pedal(Vec3),
}
impl Default for Track {
    fn default() -> Self {
        Self::load(1)
    }
}
impl Track {
    pub fn load(level: usize) -> Self {
        let data = fs::read_to_string(format!("data/track{level}.txt")).unwrap();
        let mut rows = data.lines().map(|line| {
            line.split_whitespace()
                .map(|n| n.parse::<f32>().unwrap())
                .collect::<Vec<_>>()
        });
        let header = rows.next().unwrap();
        let zones = fs::read_to_string(format!("data/speed{level}.txt"))
            .unwrap()
            .lines()
            .map(|line| {
                let r: Vec<_> = line.split_whitespace().collect();
                Zone {
                    start: r[1].parse().unwrap(),
                    end: r[2].parse().unwrap(),
                    splash: r[0] == "splash_spans",
                    limit: match r[0] {
                        "launch_spans" => r[3].parse().unwrap(),
                        "inversion_spans" => 6.8,
                        "splash_spans" => 6.,
                        _ => panic!("unknown track zone"),
                    },
                }
            })
            .collect();
        let frames: Vec<_> = rows
            .map(|r| {
                (
                    Vec3::new(r[0], r[1], r[2]),
                    Quat::from_xyzw(r[3], r[4], r[5], r[6]).normalize(),
                )
            })
            .collect();
        let (parts, buttons) = Self::joints("data/parts.txt");
        Self {
            level,
            zones,
            spans: vec![],
            length: header[0],
            top: [0., 9.6, 11.2, 13.8, 17., 20.2][level],
            start: header[1],
            end: header[2],
            spacing: Spacing::new(&frames, header[0]),
            frames,
            parts,
            buttons,
        }
    }
}
impl Track {
    fn joints(path: &str) -> (Vec<Joint>, Vec<(String, Vec3)>) {
        let mut parts = vec![Joint::Park];
        let mut buttons = vec![];
        for line in fs::read_to_string(path).unwrap().lines() {
            let row: Vec<_> = line.split_whitespace().collect();
            let f = |i: usize| row[i].parse::<f32>().unwrap();
            let point = |i| Vec3::new(f(i), f(i + 1), f(i + 2));
            if row[0] == "button" {
                buttons.push((row[1].into(), point(2)));
                continue;
            }
            assert_eq!(f(1) as usize, parts.len());
            parts.push(match row[0] {
                "car" => Joint::Car(f(2) as usize),
                "bar" => Joint::Bar(f(2) as usize, point(4)),
                "gate" => Joint::Gate(f(3), point(4), f(2) > 0.),
                "layout" => Joint::Layout(f(2) > 0.),
                "crank" => Joint::Crank(point(4)),
                "drum" => Joint::Drum(point(4)),
                "pedal" => Joint::Pedal(point(4)),
                "motor" => Joint::Motor,
                _ => panic!("unknown joint"),
            });
        }
        (parts, buttons)
    }
    pub fn temple(level: usize) -> Self {
        let mut t = Self::load(level);
        t.parts = Self::joints("data/temple.txt").0;
        t
    }
    pub fn temple_part(&self, id: usize, distance: f32, gate: f32, bars: &[f32; 12]) -> Transform {
        let car = |i: usize| {
            let a = self.pose(OFFSETS[i]);
            let b = self.coach(distance, OFFSETS[i], true);
            let rot = b.rotation * a.rotation.inverse();
            let offset = crate::temple::OFFSET;
            Transform::from_translation(offset + b.translation - rot * (offset + a.translation))
                .with_rotation(rot)
        };
        match self.parts[id] {
            Joint::Car(i) => car(i),
            Joint::Bar(i, p) => car(i / 2) * pivot(p, Quat::from_rotation_z(1.05 * bars[i])),
            Joint::Gate(sign, p, _) => pivot(
                p,
                Quat::from_rotation_y(sign * gate * gate * (3. - 2. * gate) * 1.78),
            ),
            _ => Transform::IDENTITY,
        }
    }
    pub fn install(&mut self, p: crate::course::Path) {
        self.start = p.start;
        self.end = p.end;
        self.top = p.top;
        self.length = p.length;
        self.frames = p.frames;
        self.spacing = Spacing::new(&self.frames, self.length);
        self.zones.clear();
        self.spans = p.spans;
        for span in &self.spans {
            let def = &crate::elements::DEFS[span.id];
            let limit = if def.inversion() {
                6.8
            } else if def.kind == "launch" {
                def.speed
            } else if def.kind == "splash" {
                6.
            } else {
                continue;
            };
            self.zones.push(Zone {
                start: span.start,
                end: span.end,
                limit,
                splash: def.kind == "splash",
            });
        }
    }
    pub fn descent(&self, d: f32, level: usize) -> f32 {
        let height = self.pose(d).translation.y;
        (2. * 9.8 * 0.55 * (self.top + 0.2 - height) + 9.)
            .max(9.)
            .sqrt()
            * crate::office::BOOST[level]
    }
    pub fn speed_target(&self, d: f32, mut v: f32) -> f32 {
        for zone in &self.zones {
            if zone.splash {
                if zone.contains(d) {
                    v = v.min(zone.limit)
                }
            } else if zone.contains(d) || zone.contains((d + 8.).rem_euclid(self.length)) {
                v = v.max(zone.limit)
            }
        }
        v
    }
    pub fn pose(&self, d: f32) -> Transform {
        let n = self.frames.len();
        let x = d.rem_euclid(self.length) * n as f32 / self.length;
        let (p, q) = self.frames[x as usize % n];
        let (b, r) = self.frames[(x as usize + 1) % n];
        Transform::from_translation(p.lerp(b, x.fract())).with_rotation(q.slerp(r, x.fract()))
    }
    pub fn button(&self, walker: &Walker) -> &str {
        if walker.pos.distance(Vec3::new(8.6, 3.2, 2.6)) >= 2.7 {
            return "";
        }
        let eye = walker.view();
        self.buttons
            .iter()
            .map(|(s, p)| (s, eye.forward().dot((*p - eye.translation).normalize())))
            .filter(|(_, v)| *v > 0.30f32.cos())
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map_or("", |(s, _)| s)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Waiting,
    Running,
    Arrived,
}
#[derive(Resource, Default)]
pub struct Ride {
    pub state: State,
    pub done: bool,
    pub front: bool,
    pub pedal: bool,
    pub crank: f32,
    pub stopped: bool,
    pub distance: f32,
    pub speed: f32,
    pub gate: f32,
    pub gate_target: f32,
    pub bars: [f32; 12],
    pub motor: bool,
    pub speed_level: usize,
    pub maintenance: f32,
    pub fault: f32,
    pub stops: u32,
    pub stall: f32,
    pub(crate) mash: f32,
    grace: f32,
}
pub fn approach(x: f32, target: f32, step: f32) -> f32 {
    x + (target - x).clamp(-step, step)
}
impl Ride {
    pub fn dispatch(&mut self) {
        if self.state != State::Waiting {
            return;
        }
        self.state = State::Running;
        self.speed = 0.5;
        self.stops = 0;
        self.stall = 0.;
        self.distance = 0.;
        self.mash = 99.;
        self.stopped = false;
    }
    pub fn tick(&mut self, t: &Track, dt: f32) {
        self.gate = approach(self.gate, self.gate_target, dt * 1.4);
        if self.state != State::Running {
            return;
        }
        if self.fault > 0. && self.distance > 5. {
            self.fault = (self.fault - dt).max(0.);
            self.speed = approach(self.speed, 0., dt * 3.5);
            self.distance += self.speed * dt;
            return;
        }
        self.mash += dt;
        let d = self.distance;
        let remaining = t.length - d;
        let climbing = (t.start..t.end).contains(&d);
        if climbing && !self.motor && !self.pedal {
            self.grace = 1.2;
            self.mash = 99.;
            self.front = false;
        }
        self.pedal = climbing && !self.motor;
        let factor = crate::office::BOOST[self.speed_level];
        let (target, rate) = if self.pedal {
            self.grace = (self.grace - dt).max(0.);
            let v = if self.mash < 0.45 {
                2.
            } else if self.grace > 0. {
                1.1
            } else {
                0.
            };
            (v, if v > self.speed { 2.6 } else { 7. })
        } else if climbing {
            ((2.5 + 0.15 * self.maintenance) * factor, 2.2)
        } else if d < t.start {
            (3.2 * factor, 1.5)
        } else {
            let v = t.descent(d, self.speed_level);
            (
                if remaining < 16. {
                    v.min((remaining * 0.3).max(0.9))
                } else {
                    t.speed_target(d, v)
                },
                4.5,
            )
        };
        self.speed = approach(self.speed, target, rate * dt);
        if climbing {
            self.crank =
                (self.crank + self.speed * dt * 2.4).rem_euclid(std::f32::consts::TAU * 20.);
        }
        if self.pedal && self.speed < 0.05 && target == 0. {
            if !self.stopped {
                self.stops += 1;
            }
            self.stall += dt;
            self.stopped = true;
        }
        if self.speed >= 0.3 {
            self.stopped = false;
        }
        self.distance += self.speed * dt;
        if remaining < 0.25 {
            self.distance = 0.;
            self.speed = 0.;
            self.state = State::Arrived;
            self.front = false;
        }
    }
}
pub fn controls(
    day: Res<crate::day::Day>,
    t: Res<Track>,
    mut ride: ResMut<Ride>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    walker: Res<Walker>,
) {
    if day.office.sound.open {
        return;
    }
    let action = if mouse.just_pressed(MouseButton::Left) {
        t.button(&walker)
    } else {
        ""
    };
    if !ride.done && (keys.just_pressed(KeyCode::KeyT) || action == "dispatch") {
        ride.dispatch();
    }
    if ride.state == State::Arrived && !ride.done && action == "gate_open" {
        ride.state = State::Waiting;
        ride.done = true;
    }
    if keys.just_pressed(KeyCode::KeyC) && ride.state == State::Running && !ride.pedal {
        ride.front = !ride.front;
    }
    if keys.just_pressed(KeyCode::Space) {
        ride.mash = 0.;
    }
}

#[test]
fn front_view_clears_return_rails_and_stays_centered_on_custom_tracks() {
    for level in 1..=5 {
        let mut track = Track::load(level);
        let samples = 4096;
        let step = track.length / samples as f32;
        let rails: Vec<_> = (0..samples)
            .map(|i| {
                let pose = track.pose(i as f32 * step);
                [-0.45, 0.45].map(|x| pose.transform_point(Vec3::new(x, 0.105, 0.)))
            })
            .collect();
        for i in 0..samples {
            let eye = i as f32 * step;
            let camera = front_view(&track, eye).translation;
            for pair in &rails {
                for &point in pair {
                    assert!(
                        point.distance_squared(camera) > 0.8 * 0.8,
                        "Preset {level}, eye at {eye}m close to {point:?}"
                    );
                }
            }
        }
        track.install(crate::course::Plan::preset(level).bake());
        for d in [61.2, 76.75, 111.8] {
            let pose = track.pose(d);
            assert_eq!(
                front_view(&track, d).translation,
                pose.translation + pose.up() * 1.28
            );
        }
    }
}

// The nine-metre target can fall behind the train on tight inversions.
// Ease back to the banked tangent before the look direction reverses.
fn front_view(track: &Track, eye: f32) -> Transform {
    let p = track.pose(eye);
    let next = track.pose(eye + 9.);
    let origin = p.translation + p.up() * 1.28;
    let target = next.translation + next.up() * 0.55;
    let tangent = *p.forward();
    let aim = (target - origin).normalize_or_zero();
    let blend = (aim.dot(tangent) * 2.).clamp(0., 1.);
    let direction = tangent.lerp(aim, blend * blend * (3. - 2. * blend));
    Transform::from_translation(origin).looking_to(direction, p.up())
}

#[test]
fn front_camera_stays_forward_through_inversions_and_wrap() {
    for level in 1..=5 {
        let track = Track::load(level);
        let mut reversals = 0;
        for i in 0..track.frames.len() {
            let eye = i as f32 * track.length / track.frames.len() as f32;
            let p = track.pose(eye);
            let next = track.pose(eye + 9.);
            let view = front_view(&track, eye);
            let old = (next.translation + next.up() * 0.55 - view.translation).normalize_or_zero();
            let dot = old.dot(*p.forward());
            reversals += usize::from(dot < 0.);
            assert!(view.forward().dot(*p.forward()) > 0.35);
            if dot >= 0.5 {
                assert!(view.forward().dot(old) > 0.99999);
            }
        }
        println!("track {level}: {reversals} backward samples before correction");
        assert_eq!(front_view(&track, 0.), front_view(&track, track.length));
    }
}

pub fn camera(
    day: Res<crate::day::Day>,
    t: Res<Track>,
    ride: Res<Ride>,
    mut previous: Local<bool>,
    mut walker: ResMut<Walker>,
    mut cam: Single<&mut Transform, With<Camera3d>>,
) {
    if day.office.sound.open {
        return;
    }
    if std::env::var_os("COASTER_SHOT").is_some()
        && std::env::var_os("CHECK_COUPLERS").is_some()
    {
        let first = usize::from(!day.office.extra);
        let car = |i| t.coach(ride.distance, OFFSETS[i], day.office.extra);
        let head = car(first);
        let rear = car(first + 1);
        let target = head.translation.lerp(rear.translation, 0.5) + Vec3::Y * 0.45;
        let axis = (head.translation - rear.translation).normalize_or_zero();
        let side = axis.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        **cam = Transform::from_translation(target + side * 5. + Vec3::Y * 1.2)
            .looking_at(target, Vec3::Y);
        return;
    }
    let was = std::mem::replace(&mut *previous, ride.pedal);
    if was && !ride.pedal {
        walker.pos = Vec3::new(8.6, 3.2, 4.3);
        walker.yaw = 0.;
        walker.pitch = -0.1;
        **cam = walker.view();
    }
    if ride.pedal {
        **cam = Transform::from_xyz(7.4, 4.85, 5.6).looking_at(Vec3::new(11.6, 4., -1.5), Vec3::Y);
    } else if ride.front {
        let eye = ride.distance + if day.office.extra { 6.45 } else { 4.05 };
        **cam = front_view(&t, eye);
    }
}
fn pivot(p: Vec3, q: Quat) -> Transform {
    Transform::from_translation(p - q * p).with_rotation(q)
}
#[derive(Component)]
pub struct Duplicate;
pub fn duplicate(
    mut commands: Commands,
    day: Res<crate::day::Day>,
    track: Res<Track>,
    parts: Query<
        (
            &Part,
            &Mesh3d,
            &MeshMaterial3d<StandardMaterial>,
            Option<&crate::lamps::Lamp>,
        ),
        Without<Duplicate>,
    >,
    mut created: Local<bool>,
) {
    if *created || !day.office.second {
        return;
    }
    for (part, mesh, material, lamp) in &parts {
        if matches!(track.parts[part.0], Joint::Car(_) | Joint::Bar(_, _)) {
            let mut entity =
                commands.spawn((Part(part.0), mesh.clone(), material.clone(), Duplicate));
            if let Some(lamp) = lamp {
                entity.insert(*lamp);
            }
        }
    }
    *created = true;
}
pub fn animate(
    second: Res<crate::second::Second>,
    day: Res<crate::day::Day>,
    t: Res<Track>,
    r: Res<Ride>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility, Has<Duplicate>)>,
) {
    if !r.is_changed() {
        return;
    }
    let poses = |distance| {
        OFFSETS.map(|offset| {
            let a = t.pose(offset);
            let b = t.coach(distance, offset, day.office.extra);
            let rot = b.rotation * a.rotation.inverse();
            Transform::from_translation(b.translation - rot * a.translation).with_rotation(rot)
        })
    };
    let crank = t.parts.iter().find_map(|j| {
        if let Joint::Crank(p) = j {
            Some(pivot(*p, Quat::from_rotation_z(-r.crank)))
        } else {
            None
        }
    });
    let first = poses(r.distance);
    let next = poses(second.distance);
    for (id, mut xf, mut visibility, other) in &mut parts {
        let cars = if other { &next } else { &first };
        let extra = day.office.extra;
        let show_car = |i: usize| {
            (extra || (1..=4).contains(&i))
                && !(!other && r.front && !r.pedal && i == usize::from(!extra))
        };
        let show = match t.parts[id.0] {
            Joint::Park => continue,
            Joint::Layout(long) | Joint::Gate(_, _, long) => long == extra,
            Joint::Crank(_) | Joint::Drum(_) | Joint::Pedal(_) => true,
            Joint::Motor => day.office.levels[0] > 0,
            Joint::Car(i) => show_car(i),
            Joint::Bar(i, _) => show_car(i / 2),
        };
        visibility.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !show {
            continue;
        }
        match t.parts[id.0] {
            Joint::Park | Joint::Layout(_) | Joint::Motor => continue,
            Joint::Crank(_) => *xf = crank.unwrap(),
            Joint::Drum(p) => *xf = pivot(p, Quat::from_rotation_z(-r.crank * 0.55)),
            Joint::Pedal(p) => *xf = crank.unwrap() * pivot(p, Quat::from_rotation_z(r.crank)),
            Joint::Car(i) => *xf = cars[i],
            Joint::Bar(i, p) => {
                *xf = cars[i / 2]
                    * pivot(
                        p,
                        Quat::from_rotation_z(1.05 * if other { second.bars } else { r.bars[i] }),
                    )
            }
            Joint::Gate(sign, p, _) => {
                *xf = pivot(
                    p,
                    Quat::from_rotation_y(sign * r.gate * r.gate * (3. - 2. * r.gate) * 1.78),
                )
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn train_stops_until_pedalled_and_returns() {
        let t = Track::default();
        let mut r = Ride::default();
        r.dispatch();
        for _ in 0..1800 {
            r.tick(&t, 1. / 120.)
        }
        assert!(r.pedal && r.stopped);
        let angle = r.crank;
        let at = r.distance;
        for _ in 0..120 {
            r.tick(&t, 1. / 120.)
        }
        assert_eq!(at, r.distance);
        assert_eq!(angle, r.crank);
        for i in 0..7200 {
            if i % 36 == 0 {
                r.mash = 0.;
            }
            r.tick(&t, 1. / 120.)
        }
        assert_eq!(r.state, State::Arrived);
        assert_eq!(r.distance, 0.);
        assert_ne!(angle, r.crank);
        assert!(!r.done);
    }
    #[test]
    fn seam_and_car_spacing() {
        let t = Track::default();
        assert_eq!(t.pose(0.), t.pose(t.length));
        assert!((t.pose(-3.6).translation.x + 3.6).abs() < 0.005);
    }
}

#[test]
fn prefab_trains_return_to_station() {
    for level in 1..=5 {
        let t = Track::load(level);
        assert!(t.start < t.end && t.end < t.length);
        let mut r = Ride::default();
        r.dispatch();
        r.motor = true;
        for _ in 0..18000 {
            r.tick(&t, 1. / 120.);
            assert!(t.pose(r.distance).translation.is_finite());
            if r.state == State::Arrived {
                break;
            }
        }
        assert!(r.state == State::Arrived, "course {level}");
    }
}
#[test]
fn inversion_and_launch_speed_on_approach() {
    let t = Track::load(5);
    assert!(t.zones.iter().any(|z| z.limit > 6.8));
    assert!(t.zones.iter().any(|z| z.limit == 6.8));
    for z in &t.zones {
        assert!(t.speed_target(z.start - 7.9, 3.) >= z.limit);
    }
}

#[test]
fn hour_of_motor_operation_per_preset() {
    for level in 1..=5 {
        let track = Track::load(level);
        let mut ride = Ride::default();
        let mut returns = 0;
        for _ in 0..3600 * 120 {
            if ride.state == State::Waiting {
                ride.motor = true;
                ride.dispatch();
            }
            ride.tick(&track, 1. / 120.);
            assert!(ride.distance.is_finite() && ride.speed.is_finite());
            if ride.state == State::Arrived {
                returns += 1;
                ride.state = State::Waiting;
            }
        }
        assert!(returns > 1, "course {level} returned {returns} times");
    }
}

#[test]
fn preset_frames_are_continuous_including_the_station_seam() {
    for level in 1..=5 {
        let track = Track::load(level);
        if level == 4 {
            let exit = track.zones.last().unwrap().end;
            for i in 0..=64 {
                let s = exit + (track.length - exit) * i as f32 / 64.;
                assert!(track.pose(s).up().y > 0.95, "inverted return at {s}m");
            }
        }
        let frames = &track.frames;
        for (i, &(p, q)) in frames.iter().enumerate() {
            let (_, next) = frames[(i + 1) % frames.len()];
            assert!(
                q.angle_between(next).to_degrees() < 10.,
                "preset {level}, sample {i}"
            );
            if level == 4 {
                // The old crest folded the path back onto the preceding coach.
                let s = track.length * i as f32 / frames.len() as f32;
                assert!(p.distance(track.pose(s + 2.4).translation) > 1.8);
            }
        }
    }
}

#[test]
fn separated_loop_legs_leave_room_for_the_train() {
    for level in [3, 5] {
        let track = Track::load(level);
        let n = track.frames.len();
        let skip = (5. * n as f32 / track.length).ceil() as usize;
        for i in 0..n {
            for j in i + skip..n.min(i + n - skip + 1) {
                let distance = track.frames[i].0.distance(track.frames[j].0);
                assert!(
                    distance > 2.4,
                    "preset {level} samples {i} and {j}: {distance}m"
                );
            }
        }
    }
}
