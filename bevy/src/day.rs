use crate::{
    ride::{OFFSETS, Ride, State, Track, approach},
    walk::Walker,
};
use bevy::prelude::*;

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    #[default]
    Before,
    Open,
    Summary,
    Management,
}
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Boarding {
    #[default]
    Guide,
    Boarding,
    Close,
    Check,
    Signal,
    Dispatch,
    Moving,
    Exit,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Waiting,
    Staged,
    Boarding,
    Seated,
    Exit,
    Gone,
}
pub struct Guest {
    pub second: bool,
    pub group: usize,
    pub priority: bool,
    pub place: Place,
    pub seat: usize,
    pub pos: Vec3,
    pub yaw: f32,
    pub wait: f32,
    lane: crate::lane::Lane,
    patience: f32,
    route: Vec<Vec3>,
}
fn car(seat: usize, extra: bool) -> f32 {
    OFFSETS[seat / 2 + usize::from(!extra)]
}
impl Guest {
    pub fn board(&mut self, extra: bool) {
        self.place = Place::Boarding;
        self.route
            .insert(0, Vec3::new(car(self.seat, extra) - 0.3, 3.2, 0.98));
    }

    fn walk(&mut self, dt: f32) {
        if let Some(&dest) = self.route.last() {
            let v = dest - self.pos;
            if v.length_squared() < 0.001 {
                self.route.pop();
                return;
            }
            self.yaw = v.x.atan2(v.z);
            self.pos = self.pos.move_towards(dest, dt * 1.8);
        } else if self.place == Place::Boarding {
            self.place = Place::Seated;
        } else if self.place == Place::Exit {
            self.place = Place::Gone;
        }
    }
}
#[derive(Resource)]
pub struct Day {
    pub annex: Option<Box<Day>>,
    pub temple_ready: bool,
    pub sub: bool,
    pub editor: Option<crate::editor::Editor>,
    pub office: crate::office::Office,
    pub phase: Phase,
    pub mode: Boarding,
    pub number: u32,
    pub price: i32,
    pub coins: i32,
    pub rep: f32,
    pub income: i32,
    pub riders: usize,
    pub elapsed: f32,
    pub people: Vec<Guest>,
    pub selected: Option<usize>,
    pub checked: [bool; 12],
    pub loose: Option<usize>,
    pub priority: bool,
    pub target: usize,
    pub satisfied: f32,
    pub penalty: f32,
    seed: u32,
    spawn: f32,
}
impl Default for Day {
    fn default() -> Self {
        Self {
            phase: Phase::Before,
            annex: None,
            temple_ready: false,
            sub: false,
            editor: None,
            office: crate::office::Office {
                prefab: 1,
                temple_price: 30,
                temple_goods: 20,
                temple_photo: 25,
                goods: 20,
                photo: 25,
                ..default()
            },
            mode: Boarding::Guide,
            number: 1,
            price: 30,
            coins: 800,
            rep: 0.,
            income: 0,
            riders: 0,
            elapsed: 0.,
            people: vec![],
            selected: None,
            checked: [false; 12],
            loose: None,
            priority: true,
            target: 0,
            satisfied: 0.,
            penalty: 0.,
            seed: 20261211,
            spawn: 0.,
        }
    }
}
impl Day {
    pub fn capacity(&self) -> usize {
        if self.office.extra { 12 } else { 8 }
    }
    pub fn bar_index(&self, seat: usize) -> usize {
        seat + if self.sub || self.office.extra { 0 } else { 2 }
    }

    pub fn level(&self) -> i32 {
        self.office.unlocked.max(
            [0., 80., 220., 420., 700., 1100., 1650., 2300., 3100., 4000.]
                .iter()
                .filter(|&&n| self.rep >= n)
                .count() as i32,
        )
    }
    pub fn add_rep(&mut self, gain: f32, ride: bool) {
        self.office.unlocked = self.level();
        self.rep = (self.rep + gain).max(0.);
        if ride {
            self.office.coaster_rep = (self.office.coaster_rep + gain).max(0.)
        }
        self.office.unlocked = self.level();
    }
    pub fn standard(&self) -> i32 {
        20 + 10 * self.level() + [0, 0, 5, 10, 10, 10][self.office.prefab]
    }
    pub fn expected(&self) -> usize {
        let ratio = self.price as f32 / self.standard() as f32;
        let factor = if ratio < 1. {
            1. + (1. - ratio).min(0.3) / 0.3 * 0.2
        } else {
            1. - (ratio - 1.).min(0.5) * 0.4
        };
        ((30 + 12 * self.level()) as f32
            * factor
            * if self.office.temple.is_some() {
                1.45
            } else {
                1.
            }
            * crate::office::BOOST[self.office.levels[3]]
            * [1., 0.9, 0.6][self.office.weather])
            .round() as usize
    }
    pub fn fare(&mut self, d: i32) {
        if self.phase != Phase::Open {
            self.price = (self.price + d).clamp(10, 300);
        }
    }
    pub fn roll(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }
    pub fn enter(&mut self, r: &mut Ride) {
        match self.phase {
            Phase::Before
                if r.done
                    && r.state == State::Waiting
                    && (self.office.temple.is_none() || self.temple_ready) =>
            {
                self.phase = Phase::Open;
                if self.office.temple.is_some() {
                    let mut a = Day::default();
                    a.sub = true;
                    a.phase = Phase::Open;
                    a.price = self.office.temple_price;
                    a.number = self.number;
                    a.rep = self.rep;
                    a.office = self.office.clone();
                    a.office.prefab = 1;
                    a.office.extra = false;
                    a.office.second = false;
                    a.office.temple = None;
                    a.office.timer = 100000.;
                    a.office.auto = 0.;
                    a.office.complaint = 0.;
                    a.office.buyers = 0;
                    a.office.coaster_rep = self.office.temple_rep;
                    a.office.item = self.office.temple_item;
                    a.office.goods = self.office.temple_goods;
                    a.office.photo = self.office.temple_photo;
                    a.priority = self.priority;
                    a.seed = self.seed.wrapping_add(1000);
                    self.annex = Some(Box::new(a));
                }

                self.office.timer = 42.;
                self.target = self.expected();
                self.burst(self.target.min(12));
            }
            Phase::Summary => {
                self.phase = Phase::Management;
                self.office.page = 0;
                self.recruit();
            }
            Phase::Management => {
                self.phase = Phase::Before;
                self.number += 1;
                self.next_weather();
                self.people.clear();
                self.annex = None;
                self.temple_ready = false;
                self.elapsed = 0.;
                self.spawn = 0.;
                self.income = 0;
                self.riders = 0;
                self.satisfied = 0.;
                self.penalty = 0.;
                self.selected = None;
                r.done = false;
                r.gate_target = 0.;
            }
            _ => {}
        }
    }
    pub fn visitors(&self) -> usize {
        self.people.len() + self.annex.as_ref().map_or(0, |a| a.people.len())
    }
    fn appeal(&self) -> f32 {
        1. + self.office.prefab as f32 * 0.55 + (self.office.coaster_rep / 600.).clamp(0., 1.) * 0.8
            - self.price as f32 / self.standard() as f32 * 0.85
            - self.waiting() as f32 * 0.16
    }
    fn burst(&mut self, mut left: usize) {
        while left > 0 {
            let count = (1 + (self.roll() * 4.) as usize).min(left);
            let patience = 150. + 130. * self.roll();
            let priority = self.priority && self.roll() < 0.12;
            let to_annex = self
                .annex
                .as_ref()
                .map(|a| (0.5 + (a.appeal() - self.appeal()) * 0.22).clamp(0.08, 0.92))
                .is_some_and(|chance| self.roll() < chance);
            let queue = if to_annex {
                &mut self.annex.as_mut().unwrap().people
            } else {
                &mut self.people
            };
            let group = queue.len();
            for _ in 0..count {
                queue.push(Guest {
                    second: false,
                    group,
                    priority,
                    place: Place::Waiting,
                    seat: 0,
                    pos: Vec3::ZERO,
                    yaw: 0.,
                    wait: 0.,
                    lane: crate::lane::Lane::default(),
                    patience,
                    route: vec![],
                });
            }
            left -= count;
        }
        self.line_up();
        if let Some(a) = &mut self.annex {
            a.line_up()
        }
    }
    fn line_up(&mut self) {
        let priority_waiting = self
            .people
            .iter()
            .any(|g| g.priority && g.place == Place::Waiting);
        for fast in [true, false] {
            let mut row = 0;
            let mut i = 0;
            while i < self.people.len() {
                let group = self.people[i].group;
                let start = i;
                while i < self.people.len() && self.people[i].group == group {
                    i += 1;
                }
                if self.people[start].priority != fast || self.people[start].place != Place::Waiting
                {
                    continue;
                }
                let n = i - start;
                for (j, g) in self.people[start..i].iter_mut().enumerate() {
                    let off = if j == n - 1 && n % 2 == 1 {
                        0.
                    } else if j % 2 == 0 {
                        -0.36
                    } else {
                        0.36
                    };
                    g.lane
                        .set(fast, row + j / 2, off, priority_waiting, self.elapsed == 0.);
                    (g.pos, g.yaw) = g.lane.advance(0.);
                }
                row += n.div_ceil(2);
            }
        }
    }
    pub fn waiting(&self) -> usize {
        self.people
            .iter()
            .filter(|g| g.place == Place::Waiting)
            .count()
    }
    pub fn staged(&self) -> usize {
        self.people
            .iter()
            .filter(|g| g.place == Place::Staged)
            .count()
    }
    fn free(&self, start: usize) -> Vec<usize> {
        (start * 2..self.capacity())
            .filter(|&s| {
                !self
                    .people
                    .iter()
                    .any(|g| g.place == Place::Staged && g.seat == s)
            })
            .collect()
    }
    pub fn assign(&mut self, start: usize) {
        let Some(group) = self.selected else { return };
        let seats = self.free(start);
        let members = self
            .people
            .iter()
            .filter(|g| g.group == group && g.place == Place::Waiting)
            .count();
        if members == 0 || members > seats.len() {
            return;
        }
        for (s, g) in seats.into_iter().zip(
            self.people
                .iter_mut()
                .filter(|g| g.group == group && g.place == Place::Waiting),
        ) {
            g.seat = s;
            g.place = Place::Staged;
            let x = car(s, self.sub || self.office.extra);
            g.route = vec![
                Vec3::new(x, 3.2, 1.8 + 0.9 * (s % 2) as f32),
                Vec3::new(x, 3.2, 3.55),
                Vec3::new(x, 3.2, 4.15),
            ];
            g.lane.approach(&mut g.route);
        }
        self.line_up();
        self.selected = None;
    }
    pub fn aim(&self, w: &Walker) -> Option<usize> {
        let eye = w.view();
        let mut best = None;
        let mut score = 0.22f32.cos();
        for g in &self.people {
            if g.place != Place::Waiting {
                continue;
            }
            let v = g.pos + Vec3::Y * 1.1 - eye.translation;
            let dot = eye.forward().dot(v.normalize_or_zero());
            if v.length() < 26. && dot > score {
                best = Some(g.group);
                score = dot;
            }
        }
        best
    }
    pub fn bar_aim(&self, w: &Walker) -> Option<usize> {
        let eye = w.view();
        let mut score = 0.55f32.cos();
        let mut best = None;
        for s in 0..self.capacity() {
            if self.checked[s] && self.loose != Some(s) {
                continue;
            }
            let p = Vec3::new(
                car(s, self.sub || self.office.extra) - 0.36 + 0.72 * (s % 2) as f32,
                4.25,
                0.,
            );
            let dot = eye.forward().dot((p - eye.translation).normalize());
            if w.pos.distance(p) < 3.1 && dot > score {
                best = Some(s);
                score = dot;
            }
        }
        best
    }
    pub fn inspect(&mut self, s: usize) {
        if !matches!(
            self.mode,
            Boarding::Check | Boarding::Signal | Boarding::Dispatch
        ) {
            return;
        }
        if self.checked[s] && self.loose == Some(s) {
            self.loose = None;
        }
        self.checked[s] = true;
        if self.checked[..self.capacity()].iter().all(|v| *v) && self.mode == Boarding::Check {
            self.mode = Boarding::Signal
        }
    }
    pub fn collect(&mut self, second: bool) {
        let mut income = 0;
        for g in self
            .people
            .iter()
            .filter(|g| g.place == Place::Seated && g.second == second)
        {
            income += self.price + if g.priority { (self.price + 1) / 2 } else { 0 };
            self.riders += 1;
        }
        self.coins += income;
        self.income += income;
    }
    pub fn alight(&mut self, second: bool, r: &Ride) {
        self.sell(second);
        let wait = (1. - 0.12 * self.office.power(2)).max(0.3);
        let base = 82.
            + self.office.decor.bonus(usize::from(self.sub))
            + [2., 0., -4.][self.office.weather]
            + 2. * self.office.power(4)
            + 2. * self.office.levels[4] as f32
            + ((1. - self.price as f32 / self.standard() as f32) * 25.).clamp(-15., 10.)
            - if second {
                0.
            } else {
                (r.stops as f32 * 6. + r.stall * 2.).min(30.)
            };

        for g in self
            .people
            .iter_mut()
            .filter(|g| g.place == Place::Seated && g.second == second)
        {
            self.satisfied += (base - (g.wait / 15.).min(12.) * wait).clamp(10., 100.);
            g.place = Place::Exit;
            g.pos = Vec3::new(car(g.seat, self.sub || self.office.extra) - 0.3, 3.2, -0.98);
            g.route = vec![
                Vec3::new(20., 0., -3.4),
                Vec3::new(12.8, 3.2, -3.4),
                Vec3::new(g.pos.x, 3.2, -3.4),
            ];
        }
    }
    pub fn panel(&mut self, button: &str, r: &mut Ride) {
        if self.phase != Phase::Open {
            return;
        }
        match (self.mode, button) {
            (Boarding::Guide, "gate_open") if self.staged() > 0 => {
                self.mode = Boarding::Boarding;
                r.gate_target = 1.;
                self.selected = None;
                for g in self.people.iter_mut().filter(|g| g.place == Place::Staged) {
                    g.board(self.sub || self.office.extra);
                }
            }
            (Boarding::Close, "gate_close") => {
                self.mode = Boarding::Check;
                self.office.auto = if self.office.levels[2] > 0 { 0.55 } else { 0.8 };
                r.gate_target = 0.;
                self.checked = [false; 12];
                let occupied: Vec<_> = self
                    .people
                    .iter()
                    .filter(|g| !g.second && g.place == Place::Seated)
                    .map(|g| g.seat)
                    .collect();
                self.loose = if self.roll()
                    < if self.office.power(6) > 0. {
                        0.18
                    } else {
                        0.30
                    }
                    && !occupied.is_empty()
                {
                    Some(occupied[(self.roll() * occupied.len() as f32) as usize])
                } else {
                    None
                };
            }
            (Boarding::Signal, "signal") => self.mode = Boarding::Dispatch,
            (Boarding::Dispatch, "dispatch") => {
                self.collect(false);
                self.mode = Boarding::Moving;
                r.dispatch();
                if self.loose.is_some() {
                    r.fault = 4.5;
                    self.add_rep(-5., true);
                    self.penalty += 5.;
                }
            }
            (Boarding::Moving, "gate_open") if r.state == State::Arrived => {
                self.mode = Boarding::Exit;
                r.gate_target = 1.;
                self.alight(false, r);
            }
            _ => {}
        }
    }
    pub fn advance_line(&mut self, dt: f32, r: &mut Ride) {
        let mut changed = false;
        for g in &mut self.people {
            if g.place == Place::Waiting {
                (g.pos, g.yaw) = g.lane.advance(dt);
                g.wait += dt;
                if g.wait >= g.patience {
                    g.place = Place::Gone;
                    changed = true;
                    if self.selected == Some(g.group) {
                        self.selected = None;
                    }
                }
            } else {
                g.walk(dt);
            }
        }
        if changed {
            self.line_up();
        }
        if self.mode == Boarding::Boarding
            && !self
                .people
                .iter()
                .any(|g| !g.second && g.place == Place::Boarding)
        {
            self.mode = Boarding::Close;
        }
        if self.mode == Boarding::Exit
            && !self
                .people
                .iter()
                .any(|g| g.place == Place::Exit && g.pos.z > -2.75)
        {
            r.state = State::Waiting;
            self.mode = Boarding::Guide;
            self.loose = None;
        }
        if self.mode == Boarding::Moving && r.fault == 0. {
            self.loose = None;
        }
        for i in 0..self.capacity() {
            let target = if matches!(
                self.mode,
                Boarding::Check | Boarding::Signal | Boarding::Dispatch | Boarding::Moving
            ) {
                if self.loose == Some(i) {
                    0.75 / 1.05
                } else {
                    1.
                }
            } else {
                0.
            };
            let idx = self.bar_index(i);
            r.bars[idx] = approach(r.bars[idx], target, dt * 2.2);
        }
    }
    pub fn tick(&mut self, dt: f32, r: &mut Ride) {
        if self.phase != Phase::Open {
            return;
        }
        self.elapsed += dt;
        self.manage(r, dt);
        self.spawn += dt;
        if self.elapsed < 315.
            && self.visitors() < self.target
            && self.spawn >= 288. / self.target.saturating_sub(12).max(1) as f32
        {
            self.spawn = 0.;
            let n = 1 + (self.roll() * 2.) as usize;
            self.burst(n.min(self.target - self.visitors()));
        }
        self.advance_line(dt, r);
        if self.elapsed >= 360.
            && self
                .annex
                .as_ref()
                .is_none_or(|a| a.people.iter().all(|g| g.place == Place::Gone))
            && self.mode == Boarding::Guide
            && self.people.iter().all(|g| g.place == Place::Gone)
        {
            let sat = self.satisfied / self.riders.max(1) as f32 - self.penalty;
            let gain = self.visitors() as f32
                * 0.9
                * 0.15
                * if sat >= 80. {
                    1.2
                } else if sat < 60. {
                    0.5
                } else {
                    1.
                };
            let share = self
                .annex
                .as_ref()
                .map_or(0., |a| gain * a.riders as f32 / self.riders.max(1) as f32);
            self.office.temple_rep += share;
            self.add_rep(gain - share, true);
            self.add_rep(share, false);
            self.phase = Phase::Summary;
            self.office.complaint = 0.;
            self.coins -= self.office.wages();
            self.office.history.push([
                self.number as i32,
                self.visitors() as i32,
                self.riders as i32,
                self.income - self.office.wages(),
            ]);
            r.gate_target = 0.;
        }
    }
}
pub fn operate(
    mut day: ResMut<Day>,
    mut r: ResMut<Ride>,
    t: Res<Track>,
    w: Res<Walker>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
) {
    if day.editor.is_some() || day.office.page >= 10 || day.office.sound.open {
        return;
    }
    if day.office.complaint > 0. {
        for (i, k) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
            .into_iter()
            .enumerate()
        {
            if keys.just_pressed(k) {
                day.resolve(i);
            }
        }
    }
    if keys.just_pressed(KeyCode::Enter) {
        day.enter(&mut r);
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        day.fare(-5);
    }
    if keys.just_pressed(KeyCode::KeyX) {
        day.fare(5);
    }
    if day.phase != Phase::Open {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        day.selected = None;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        if day.mode == Boarding::Guide {
            day.selected = day.aim(&w);
        } else if let Some(i) = day.bar_aim(&w) {
            if r.bars[day.bar_index(i)] >= 0.7 {
                day.inspect(i);
            }
        }
    }
    if buttons.just_pressed(MouseButton::Left) && day.selected.is_none() {
        day.panel(t.button(&w), &mut r);
    }
    day.tick(time.delta_secs(), &mut r);
}

#[derive(Component)]
pub struct Person(usize, bool);
pub fn show_guests(
    site: Res<crate::temple::Temple>,
    second: Res<crate::second::Second>,
    mut commands: Commands,
    day: Res<Day>,
    r: Res<Ride>,
    t: Res<Track>,
    models: Res<crate::park::Guests>,
    mut people: Query<(&Person, &mut Transform, &mut Visibility)>,
    mut created: Local<usize>,
) {
    while *created < day.visitors() {
        let i = *created;
        for seated in [false, true] {
            for (mesh, material) in &models.0[i % 6 * 2 + seated as usize] {
                commands.spawn((
                    Person(i, seated),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Visibility::Hidden,
                ));
            }
        }
        *created += 1;
    }
    for (person, mut xf, mut visible) in &mut people {
        let other = person.0 >= day.people.len();
        let guest = if other {
            day.annex
                .as_ref()
                .and_then(|a| a.people.get(person.0 - day.people.len()))
        } else {
            day.people.get(person.0)
        };
        let Some(g) = guest else {
            *visible = Visibility::Hidden;
            continue;
        };
        if (!other && !g.second && r.front && !r.pedal && person.1 && g.seat < 2)
            || g.place == Place::Gone
            || (g.place == Place::Seated) != person.1
        {
            *visible = Visibility::Hidden;
            continue;
        }
        *visible = Visibility::Visible;
        *xf = if person.1 {
            let pose = if other {
                site.track
                    .as_ref()
                    .unwrap()
                    .pose(site.ride.distance + car(g.seat, true))
            } else {
                t.pose(
                    (if g.second {
                        second.distance
                    } else {
                        r.distance
                    }) + car(g.seat, day.office.extra),
                )
            };
            pose * Transform::from_xyz(if g.seat % 2 == 0 { -0.36 } else { 0.36 }, 0.84, 0.44)
        } else {
            Transform::from_translation(g.pos).with_rotation(Quat::from_rotation_y(g.yaw))
        };
        if other {
            xf.translation += crate::temple::OFFSET;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_required_and_fares_locked() {
        let mut d = Day::default();
        let mut r = Ride::default();
        d.enter(&mut r);
        assert_eq!(d.phase, Phase::Before);
        d.fare(-100);
        assert_eq!(d.price, 10);
        r.done = true;
        d.enter(&mut r);
        d.fare(5);
        assert_eq!(d.price, 10);
        assert_eq!(d.waiting(), 12);
    }
    #[test]
    fn signal_required_and_revenue_once() {
        let mut d = Day::default();
        let mut r = Ride::default();
        r.done = true;
        d.enter(&mut r);
        d.selected = Some(0);
        d.assign(0);
        let n = d.staged();
        d.priority = false;
        for g in &mut d.people {
            g.priority = false;
        }
        assert!(n > 0);
        d.panel("gate_open", &mut r);
        for _ in 0..500 {
            d.tick(0.05, &mut r);
        }
        assert_eq!(d.mode, Boarding::Close);
        d.panel("gate_close", &mut r);
        for i in 0..8 {
            d.inspect(i);
        }
        d.panel("dispatch", &mut r);
        assert_eq!(r.state, State::Waiting);
        d.panel("signal", &mut r);
        d.panel("dispatch", &mut r);
        d.panel("dispatch", &mut r);
        assert_eq!(r.state, State::Running);
        assert_eq!(d.income, 30 * n as i32);
        r.state = State::Arrived;
        d.panel("gate_open", &mut r);
        for _ in 0..20 {
            d.tick(0.1, &mut r);
        }
        assert_eq!(d.mode, Boarding::Guide);
    }
    #[test]
    fn close_after_last_guest_and_require_next_test() {
        let mut d = Day::default();
        let mut r = Ride::default();
        r.done = true;
        d.enter(&mut r);
        for _ in 0..650 {
            d.tick(1., &mut r);
        }
        assert_eq!(d.phase, Phase::Summary);
        let rep = d.rep;
        d.enter(&mut r);
        d.enter(&mut r);
        assert_eq!(d.number, 2);
        assert_eq!(d.rep, rep);
        assert!(!r.done);
    }
}
