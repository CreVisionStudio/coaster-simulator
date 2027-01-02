//! Management and end-of-day accounting. Keep the original save untouched.
use crate::{
    day::{Boarding, Day, Phase, Place},
    ride::Ride,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};
const COSTS: [[i32; 3]; 7] = [
    [4000, 0, 0],
    [4500, 0, 0],
    [6000, 0, 0],
    [2000, 5000, 10000],
    [3000, 6000, 12000],
    [2500, 5000, 10000],
    [1500, 3000, 6000],
];
pub const LABELS: [&str; 7] = [
    "モーター化",
    "自動発車",
    "自動バー確認",
    "集客アップ",
    "速度アップ",
    "スタッフトレーニング",
    "物販効率",
];
pub const POSTS: [&str; 7] = [
    "未配置",
    "運転",
    "案内",
    "クレーム対応",
    "清掃",
    "物販",
    "整備",
];
pub const ITEMS: [(&str, i32, f32); 6] = [
    ("遺跡キーホルダー", 20, 1.),
    ("探検ハット", 35, 0.8),
    ("トロッコミニチュア", 60, 0.55),
    ("石像ぬいぐるみ", 45, 0.7),
    ("探検マップ", 15, 1.15),
    ("黄金コインチョコ", 10, 1.3),
];
pub const BOOST: [f32; 4] = [1., 1.10, 1.2, 1.35];
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Employee {
    pub name: String,
    pub stars: usize,
    pub post: usize,
}
impl Employee {
    pub fn wage(&self) -> i32 {
        [0, 150, 250, 400][self.stars]
    }
}
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Office {
    #[serde(default)]
    pub sound: crate::sound::Settings,
    #[serde(default)]
    pub tutorial_done: bool,
    #[serde(default)]
    pub decor: crate::decor::Decor,
    #[serde(skip)]
    pub palette: crate::decor::Palette,
    #[serde(default)]
    pub land: crate::land::Land,
    #[serde(skip)]
    pub tools: crate::land::Tools,
    #[serde(default)]
    pub temple_cost: i32,
    #[serde(default)]
    pub temple_item: usize,

    #[serde(default = "fare_default")]
    pub temple_price: i32,
    #[serde(default = "goods_default")]
    pub temple_goods: i32,
    #[serde(default = "photo_default")]
    pub temple_photo: i32,
    #[serde(default)]
    pub temple_rep: f32,

    #[serde(default)]
    pub temple_prefab: usize,
    #[serde(default)]
    pub temple: Option<crate::course::Plan>,
    #[serde(default)]
    pub temple_basis: i32,
    #[serde(default)]
    pub custom: Option<crate::course::Plan>,
    #[serde(default)]
    pub basis: i32,
    #[serde(default)]
    pub second: bool,
    #[serde(skip)]
    pub buyers: usize,
    #[serde(skip)]
    pub second_sale: bool,
    #[serde(default)]
    pub extra: bool,
    #[serde(default = "first_course")]
    pub prefab: usize,
    #[serde(default)]
    pub unlocked: i32,
    #[serde(default)]
    pub coaster_rep: f32,
    pub levels: [usize; 7],
    pub staff: Vec<Employee>,
    pub seen: u32,
    pub item: usize,
    pub goods: i32,
    pub photo: i32,
    pub history: Vec<[i32; 4]>,
    #[serde(skip)]
    pub page: usize,
    #[serde(skip)]
    pub candidates: Vec<Employee>,
    #[serde(skip)]
    pub timer: f32,
    #[serde(skip)]
    pub complaint: f32,
    #[serde(skip)]
    pub auto: f32,
    #[serde(skip)]
    pub weather: usize,
}
impl Office {
    pub fn cost(&self, i: usize) -> Option<i32> {
        COSTS[i]
            .get(self.levels[i])
            .filter(|&&n| n > 0)
            .map(|n| n * 17)
    }
    pub fn power(&self, post: usize) -> f32 {
        self.staff.iter().find(|s| s.post == post).map_or(0., |s| {
            s.stars as f32 * [1., 1.25, 1.50, 1.8][self.levels[5]]
        })
    }
    pub fn wages(&self) -> i32 {
        self.staff.iter().map(Employee::wage).sum()
    }
    pub fn rotate(&mut self, i: usize) {
        let post = self.staff[i].post;
        let next = (post + 1) % POSTS.len();
        if next > 0
            && let Some(s) = self.staff.iter_mut().find(|s| s.post == next)
        {
            s.post = post;
        }
        self.staff[i].post = next;
    }
}
impl Day {
    pub fn buy(&mut self, i: usize) {
        if self.phase == Phase::Management
            && let Some(cost) = self.office.cost(i)
            && self.coins >= cost
        {
            self.coins -= cost;
            self.office.levels[i] += 1;
        }
    }
    pub fn recruit(&mut self) {
        self.office.candidates.clear();
        let names = include_str!("../tools/names.txt")
            .lines()
            .collect::<Vec<_>>();
        let mut seed = self.number * 7919 + 1357;
        while self.office.candidates.len() < 3 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let name = names[(seed as usize >> 8) % names.len()];
            if self
                .office
                .staff
                .iter()
                .chain(&self.office.candidates)
                .any(|s| s.name == name)
            {
                continue;
            }
            let stars = match seed % 100 {
                0..45 => 1,
                45..80 => 2,
                _ => 3,
            };
            self.office.candidates.push(Employee {
                name: name.into(),
                stars,
                post: 0,
            });
        }
    }
    pub fn hire(&mut self, i: usize) {
        if self.phase != Phase::Management
            || i >= self.office.candidates.len()
            || self.office.staff.len() >= (self.level() - 2).max(0) as usize
        {
            return;
        }
        let mut person = self.office.candidates.remove(i);
        person.post = (1..=6).find(|&p| self.office.power(p) == 0.).unwrap_or(0);
        self.office.staff.push(person);
    }
    pub fn sell(&mut self, second: bool) {
        self.office.buyers = 0;
        self.office.second_sale = second;
        let (_, base, pop) = ITEMS[self.office.item];
        let skill = self.office.power(5);
        let lv = self.office.levels[6];
        let mult = [1., 1.15, 1.30, 1.50][lv];
        let goods = (0.30 * pop * (base as f32 / self.office.goods as f32).powf(0.7)
            + 0.05 * skill
            + 0.02 * lv as f32)
            .clamp(0.02, 0.92);
        let photo =
            (0.22 * (25. / self.office.photo as f32).powf(0.7) + 0.04 * skill + 0.02 * lv as f32)
                .clamp(0., 0.9);
        for _ in 0..self
            .people
            .iter()
            .filter(|g| g.second == second && g.place == Place::Seated)
            .count()
        {
            for (prob, price, picture) in [
                (goods, self.office.goods, false),
                (photo, self.office.photo, true),
            ] {
                if self.roll() < prob {
                    self.office.buyers += usize::from(picture);
                    let income = (price as f32 * mult).round() as i32;
                    self.income += income;
                    self.coins += income;
                }
            }
        }
    }
    pub fn resolve(&mut self, choice: usize) {
        if self.office.complaint <= 0. {
            return;
        }
        let gain = match choice {
            0 => 2.,
            1 => {
                self.coins -= 2 * self.price;
                5.
            }
            2 if self.roll() < (0.55 + 0.1 * self.office.power(3)).min(0.95) => 4.,
            2 => {
                self.penalty += 4.;
                -3.
            }
            _ => {
                self.penalty += 6.;
                -6.
            }
        };
        self.add_rep(gain, false);
        self.office.complaint = 0.;
    }
    pub fn manage(&mut self, r: &mut Ride, dt: f32) {
        if self.office.complaint > 0. {
            if self.office.seen != 1 && self.office.complaint <= dt {
                self.resolve(3)
            } else if self.office.seen != 1 {
                self.office.complaint -= dt;
            }
        } else {
            self.office.timer -= dt;
            if self.office.timer <= 0. && self.elapsed < 360. {
                self.office.timer =
                    (55. + 40. * self.roll()) * if self.office.power(6) > 0. { 1.3 } else { 1. };
                self.office.seen += 1;
                if self.office.seen > 3
                    && self.office.power(3) > 0.
                    && self.roll() < (0.30 + 0.2 * self.office.power(3)).min(0.95)
                {
                    self.add_rep(2., false);
                } else {
                    self.office.complaint = if self.office.seen <= 3 { 90. } else { 45. };
                }
            }
        }
        self.office.auto -= dt;
        if self.office.auto > 0. {
            return;
        }
        let operator = self.office.power(1);
        match self.mode {
            Boarding::Check if self.office.levels[2] > 0 || operator > 0. => {
                if let Some(s) = (0..self.capacity())
                    .find(|&s| !self.checked[s] && r.bars[self.bar_index(s)] > 0.7)
                {
                    if self.loose == Some(s) {
                        self.loose = None;
                    }
                    self.inspect(s);
                    self.office.auto = if self.office.levels[2] > 0 {
                        0.32
                    } else {
                        (1.35 - 0.25 * operator).max(0.3)
                    };
                }
            }
            Boarding::Signal if self.office.levels[1] > 0 || operator > 0. => {
                self.panel("signal", r);
                self.office.auto = 0.9;
            }
            Boarding::Dispatch if self.office.levels[1] > 0 || operator > 0. => {
                self.panel("dispatch", r)
            }
            _ => {}
        }
    }
    pub fn next_weather(&mut self) {
        let x = self.roll();
        self.office.weather = if self.number == 1 || x < 0.55 {
            0
        } else if x < 0.85 {
            1
        } else {
            2
        };
    }
}
#[derive(Serialize, Deserialize)]
struct Save {
    version: u32,
    day: u32,
    coins: i32,
    rep_pt: f32,
    ticket_price: i32,
    priority_enabled: bool,
    office: Office,
}
impl Save {
    fn from_day(d: &Day) -> Self {
        Self {
            version: 1,
            day: d.number + 1,
            coins: d.coins,
            rep_pt: d.rep,
            ticket_price: d.price,
            priority_enabled: d.priority,
            office: d.office.clone(),
        }
    }
    fn restore(self) -> Result<Day, &'static str> {
        if self.version != 1
            || self.office.sound.volume > 100
            || !self.office.land.valid()
            || !self.office.decor.valid()
            || self.office.temple_prefab > 5
            || (self.office.temple_prefab != 0
                && (self.office.temple.is_none()
                    || self.office.temple_cost != COURSE_COST[self.office.temple_prefab] * 17
                    || self.office.temple_basis != 0))
            || self.office.temple_item >= ITEMS.len()
            || !(10..=300).contains(&self.office.temple_price)
            || !(5..=150).contains(&self.office.temple_goods)
            || !(5..=150).contains(&self.office.temple_photo)
            || self.office.temple.as_ref().is_some_and(|p| {
                !p.valid()
                    || (self.office.temple_prefab == 0
                        && self.office.temple_basis != p.bake().cost(p.steel))
            })
            || self
                .office
                .custom
                .as_ref()
                .is_some_and(|p| !p.valid() || self.office.basis != p.bake().cost(p.steel))
            || !(1..=5).contains(&self.office.prefab)
            || !(0..=10).contains(&self.office.unlocked)
            || self.day == 0
            || self.office.item >= ITEMS.len()
            || self.office.levels.iter().any(|&n| n > 3)
            || self
                .office
                .staff
                .iter()
                .any(|s| s.post > 6 || !(1..=3).contains(&s.stars))
        {
            return Err("invalid Bevy save");
        }
        let mut d = Day::default();
        d.number = self.day;
        d.coins = self.coins;
        d.rep = self.rep_pt;
        d.price = self.ticket_price;
        d.priority = self.priority_enabled;
        d.office = self.office;
        d.office.unlocked = d.level();
        d.next_weather();
        Ok(d)
    }
}
pub fn path() -> PathBuf {
    let base = ["XDG_DATA_HOME", "APPDATA"]
        .into_iter()
        .find_map(std::env::var_os)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share")
        });
    base.join("coaster-bevy/save.json")
}
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub enum SaveStatus {
    #[default]
    Normal,
    Recovered,
    ReadOnly,
    Busy,
    Failed,
}

fn decode(bytes: &[u8]) -> Option<Day> {
    serde_json::from_slice::<Save>(bytes).ok()?.restore().ok()
}

fn read_save(p: &std::path::Path) -> (Day, SaveStatus) {
    let primary = fs::read(p);
    if let Ok(bytes) = &primary {
        if let Some(day) = decode(bytes) {
            return (day, SaveStatus::Normal);
        }
        // Older builds must not roll back a save from a future version.
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(bytes)
            && v.get("version").is_some_and(|n| n.as_u64() != Some(1))
        {
            return (Day::default(), SaveStatus::ReadOnly);
        }
    }
    let backup = fs::read(p.with_extension("bak"));
    if let Ok(bytes) = &backup
        && let Some(day) = decode(bytes)
    {
        return (day, SaveStatus::Recovered);
    }
    if [primary, backup]
        .iter()
        .all(|r| matches!(r,Err(e) if e.kind()==io::ErrorKind::NotFound))
    {
        (Day::default(), SaveStatus::Normal)
    } else {
        (Day::default(), SaveStatus::ReadOnly)
    }
}

// Lock a stable sibling: save.json itself is atomically replaced.
// The OS releases the lock on process exit, including abnormal termination.
#[derive(Resource)]
pub struct SaveSession {
    _lock: fs::File,
    pub path: PathBuf,
}

fn open_session(path: PathBuf) -> (Day, SaveStatus, Option<SaveSession>) {
    let acquire = || -> Result<fs::File, fs::TryLockError> {
        fs::create_dir_all(path.parent().unwrap()).map_err(fs::TryLockError::Error)?;
        let file = fs::File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path.with_extension("lock"))
            .map_err(fs::TryLockError::Error)?;
        file.try_lock()?;
        Ok(file)
    };
    // Acquire before reading. A competing session may view the snapshot
    // but never becomes writable, even if the first player later exits.
    let lock = acquire();
    let (day, status) = read_save(&path);
    match lock {
        Ok(file) => (day, status, Some(SaveSession { _lock: file, path })),
        Err(error) => {
            eprintln!("Save lock at {}: {error}", path.display());
            let reason = match error {
                fs::TryLockError::WouldBlock => SaveStatus::Busy,
                fs::TryLockError::Error(_) => SaveStatus::ReadOnly,
            };
            (day, reason, None)
        }
    }
}

pub fn load() -> (Day, SaveStatus, Option<SaveSession>) {
    if std::env::var_os("COASTER_SHOT").is_some()
        || std::env::var_os("COASTER_BENCH_SWITCH").is_some()
    {
        return (Day::default(), SaveStatus::Normal, None);
    }
    let result = open_session(path());
    if result.1 != SaveStatus::Normal {
        eprintln!("Save {:?} at {}", result.1, path().display());
    }
    result
}

fn replace_file(p: &std::path::Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    // An interrupted run may leave a temporary file behind. Never
    // truncate it when a process ID is reused, even if it aliases a save.
    let mut slot = 0;
    let (tmp, mut file) = loop {
        let tmp = p.with_added_extension(format!("{}.{slot}.tmp", std::process::id()));
        match fs::File::create_new(&tmp) {
            Ok(file) => break (tmp, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && slot < 64 => slot += 1,
            Err(e) => return Err(e),
        }
    };
    let written = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    if let Err(error) = written.and_then(|_| fs::rename(&tmp, p)) {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    // Persist the rename before the next generation is replaced.
    #[cfg(target_os = "linux")]
    fs::File::open(p.parent().unwrap())?.sync_all()?;
    Ok(())
}

fn rotate_backup(p: &std::path::Path, previous: &[u8]) -> io::Result<()> {
    let backup = p.with_extension("bak");
    match fs::read(&backup) {
        Ok(bytes) if bytes == previous => return Ok(()),
        Ok(bytes) if decode(&bytes).is_none() => {
            // This can also be a newer save format. Preserve it byte for
            // byte before rotating, or abort without changing either slot.
            let archive = p.with_extension(format!("unreadable-{}.bak", blake3::hash(&bytes)));
            replace_file(&archive, &bytes)?;
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    replace_file(&backup, previous)
}

fn write_save(p: &std::path::Path, bytes: &[u8]) -> io::Result<()> {
    if decode(bytes).is_none() {
        return Err(io::Error::other("invalid new save"));
    }
    fs::create_dir_all(p.parent().unwrap())?;
    match fs::read(p) {
        Ok(old) if old == bytes => return Ok(()),
        Ok(old) if decode(&old).is_some() => rotate_backup(p, &old)?,
        Ok(old) => {
            if read_save(p).1 != SaveStatus::Recovered {
                return Err(io::Error::other("refusing to replace unreadable save"));
            }
            // Keep the failed original for recovery, even after a new save.
            let damaged = p.with_extension(format!("damaged-{}.json", blake3::hash(&old)));
            replace_file(&damaged, &old)?;
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    replace_file(p, bytes)
}

pub fn save(
    d: Res<Day>,
    session: Option<Res<SaveSession>>,
    mut status: ResMut<SaveStatus>,
    mut retry: Local<Option<std::time::Instant>>,
    mut last: Local<Vec<u8>>,
) {
    let Some(session) = session else {
        return;
    };
    if !matches!(d.phase, Phase::Management | Phase::Summary)
        || matches!(*status, SaveStatus::ReadOnly | SaveStatus::Busy)
    {
        return;
    }
    if let Some(when) = *retry {
        if std::time::Instant::now() < when {
            return;
        }
    } else if !d.is_changed() {
        return;
    }
    let bytes = serde_json::to_vec(&Save::from_day(&d)).unwrap();
    if *last == bytes && retry.is_none() {
        return;
    }
    if let Err(e) = write_save(&session.path, &bytes) {
        eprintln!("Save failed: {e}");
        *retry = Some(std::time::Instant::now() + std::time::Duration::from_secs(5));
        *status = SaveStatus::Failed;
    } else {
        *last = bytes;
        *retry = None;
        *status = SaveStatus::Normal;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pricing_and_resume() {
        let mut d = Day::default();
        d.phase = Phase::Management;
        d.buy(0);
        assert_eq!(d.coins, 800);
        d.coins = 80000;
        d.buy(0);
        d.buy(0);
        assert_eq!(d.coins, 12000);
        let saved = serde_json::to_vec(&Save::from_day(&d)).unwrap();
        let next = serde_json::from_slice::<Save>(&saved)
            .unwrap()
            .restore()
            .unwrap();
        assert_eq!(next.number, 2);
        assert_eq!(next.office.levels[0], 1);
        assert_eq!(next.phase, Phase::Before);
    }
    #[test]
    fn capacity_and_wages() {
        let mut d = Day::default();
        d.phase = Phase::Management;
        d.recruit();
        d.hire(0);
        assert_eq!(d.office.wages(), 0);
        d.rep = 220.;
        d.hire(0);
        d.hire(0);
        assert_eq!(d.office.staff.len(), 1);
        assert!(d.office.wages() >= 150);
    }
    #[test]
    fn complaint_refund_once() {
        let mut d = Day::default();
        d.office.complaint = 90.;
        d.resolve(1);
        d.resolve(1);
        assert_eq!(d.coins, 740);
        assert_eq!(d.rep, 5.);
    }
}

#[test]
fn unlocked_level_survives_loss_and_save() {
    let mut d = Day::default();
    d.add_rep(220., true);
    d.add_rep(-6., false);
    d.add_rep(-5., true);
    let next = Save::from_day(&d).restore().unwrap();
    assert_eq!(next.rep, 209.);
    assert_eq!(next.office.coaster_rep, 215.);
    assert_eq!(next.level(), 3);
    assert_eq!(next.standard(), 50);
}

fn first_course() -> usize {
    1
}
pub const COURSE_COST: [i32; 6] = [0, 4500, 6500, 14000, 30000, 60000];
impl Day {
    pub fn quote(&self, level: usize) -> i32 {
        COURSE_COST[level] * 17
            - if self.office.custom.is_some() {
                self.office.basis
            } else {
                COURSE_COST[self.office.prefab] * 17
            } / 2
    }
    pub fn replace_track(&mut self, level: usize) {
        if self.phase != Phase::Management
            || !(1..=5).contains(&level)
            || (level == self.office.prefab && self.office.custom.is_none())
            || self.level() < level as i32
            || self.coins < self.quote(level)
        {
            return;
        }
        self.coins -= self.quote(level);
        self.office.prefab = level;
        self.office.custom = None;
        self.office.decor.themes[0] = 0;
        self.office.basis = 0;
    }
}

#[test]
fn rebuild_requires_unlock_and_deducts_net_cost_once() {
    let mut d = Day::default();
    d.phase = Phase::Management;
    d.coins = 72000;
    d.replace_track(2);
    assert_eq!(d.office.prefab, 1);
    d.add_rep(80., false);
    d.replace_track(2);
    assert_eq!(d.office.prefab, 1);
    d.coins = 72250;
    d.replace_track(2);
    d.replace_track(2);
    let restored = Save::from_day(&d).restore().unwrap();
    assert_eq!(restored.coins, 0);
    assert_eq!(restored.office.prefab, 2);
    assert_eq!(restored.standard(), 45);
}

pub const EXTRA_COST: i32 = 4000 * 17;
impl Day {
    pub fn extend_train(&mut self) {
        if self.phase == Phase::Management && !self.office.extra && self.coins >= EXTRA_COST {
            self.coins -= EXTRA_COST;
            self.office.extra = true;
        }
    }
}
#[test]
fn extra_cars_add_four_checks() {
    let mut d = Day::default();
    assert_eq!(d.bar_index(0), 2);
    d.coins = EXTRA_COST * 2;
    d.phase = Phase::Management;
    d.extend_train();
    d.extend_train();
    assert_eq!(d.coins, EXTRA_COST);
    assert_eq!(d.capacity(), 12);
    assert_eq!(d.bar_index(11), 11);
    d.mode = Boarding::Check;
    for s in 0..11 {
        d.inspect(s)
    }
    assert_eq!(d.mode, Boarding::Check);
    d.inspect(11);
    assert_eq!(d.mode, Boarding::Signal);
}

#[test]
fn custom_layout_round_trip() {
    let mut d = Day::default();
    let p = crate::course::Plan::preset(1);
    d.office.basis = p.bake().cost(p.steel);
    d.office.custom = Some(p);
    let json = serde_json::to_vec(&Save::from_day(&d)).unwrap();
    let mut next = serde_json::from_slice::<Save>(&json)
        .unwrap()
        .restore()
        .unwrap();
    assert_eq!(next.office.custom, d.office.custom);
    next.office.custom.as_mut().unwrap().pts.clear();
    assert!(Save::from_day(&next).restore().is_err());
}

fn fare_default() -> i32 {
    30
}
fn goods_default() -> i32 {
    20
}
fn photo_default() -> i32 {
    25
}

impl Day {
    pub fn remove_temple(&mut self) {
        if self.phase == Phase::Management
            && self.office.page == 8
            && self.office.temple.take().is_some()
        {
            self.coins += self.office.temple_cost / 2;
            self.office.temple_prefab = 0;
            self.office.temple_cost = 0;
            self.office.decor.clear_second();
            self.office.temple_basis = 0;
            self.office.page = 6;
            self.annex = None;
            self.temple_ready = false;
        }
    }
}
#[test]
fn independent_shop_and_removal() {
    let mut d = Day::default();
    d.office.temple = Some(crate::course::Plan::preset(1));
    d.office.temple_cost = crate::temple::initial_price();
    d.office.temple_basis = d.office.temple_cost - 76500;
    d.office.temple_price = 45;
    d.office.temple_goods = 35;
    d.office.temple_item = 1;
    d.office.levels[..3].fill(1);
    let mut next = Save::from_day(&d).restore().unwrap();
    next.temple_ready = true;
    let mut r = Ride::default();
    r.done = true;
    next.enter(&mut r);
    let a = next.annex.as_ref().unwrap();
    assert_eq!((a.price, a.office.goods, a.office.item), (45, 35, 1));
    assert_eq!(next.price, 30);
    next.phase = Phase::Management;
    next.remove_temple();
    assert!(next.office.temple.is_some());
    next.office.page = 8;
    next.remove_temple();
    next.remove_temple();
    assert_eq!(next.coins, 800 + crate::temple::initial_price() / 2);
}

impl Day {
    pub fn temple_quote(&self, level: usize) -> i32 {
        COURSE_COST[level] * 17 - self.office.temple_cost / 2
    }
    pub fn replace_temple(&mut self, level: usize) {
        if self.phase != Phase::Management
            || self.editor.is_some()
            || self.office.temple.is_none()
            || !(1..=5).contains(&level)
            || self.office.temple_prefab == level
            || self.level() < level as i32
            || self.coins < self.temple_quote(level)
        {
            return;
        }
        self.coins -= self.temple_quote(level);
        self.office.temple_prefab = level;
        self.office.temple_cost = COURSE_COST[level] * 17;
        self.office.temple_basis = 0;
        self.office.temple = Some(crate::course::Plan::preset(level));
        self.office.decor.themes[1] = 0;
        self.temple_ready = false;
    }
}
#[test]
fn temple_trade_in() {
    let mut d = Day::default();
    d.phase = Phase::Management;
    d.add_rep(1100., false);
    d.coins = 2000000;
    d.replace_temple(5);
    assert_eq!(d.office.temple_prefab, 0);
    d.office.temple = Some(crate::course::Plan::preset(1));
    d.office.temple_cost = crate::temple::initial_price();
    let price = d.temple_quote(5);
    d.coins = price - 1;
    d.replace_temple(5);
    assert_eq!(d.office.temple_prefab, 0);
    d.coins += 1;
    d.replace_temple(5);
    assert_eq!(d.coins, 0);
    assert_eq!(d.office.prefab, 1);
    assert_eq!(
        Save::from_day(&d).restore().unwrap().office.temple_prefab,
        5
    );
    d.replace_temple(1);
    assert_eq!(d.coins, COURSE_COST[5] * 17 / 2 - 76500);
}

#[test]
fn interrupted_save_preserves_the_last_valid_generation() {
    let dir = std::env::temp_dir().join(format!(
        "coaster-recovery-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let p = dir.join("save.json");
    let mut d = Day::default();
    assert_eq!(read_save(&p).1, SaveStatus::Normal);
    let first = serde_json::to_vec(&Save::from_day(&d)).unwrap();
    write_save(&p, &first).unwrap();
    d.coins += 100;
    let second = serde_json::to_vec(&Save::from_day(&d)).unwrap();
    write_save(&p, &second).unwrap();
    assert_eq!(read_save(&p).0.coins, d.coins);
    fs::write(&p, b"{").unwrap();
    let (restored, status) = read_save(&p);
    assert_eq!(status, SaveStatus::Recovered);
    assert_eq!(restored.coins, d.coins - 100);
    write_save(&p, &second).unwrap();
    assert_eq!(fs::read(p.with_extension("bak")).unwrap(), first);
    assert_eq!(
        fs::read(p.with_extension(format!("damaged-{}.json", blake3::hash(b"{")))).unwrap(),
        b"{"
    );
    fs::write(&p, br#"{"version":2}"#).unwrap();
    assert_eq!(read_save(&p).1, SaveStatus::ReadOnly);
    assert!(write_save(&p, &second).is_err());
    assert_eq!(fs::read(&p).unwrap(), br#"{"version":2}"#);
    fs::write(&p, b"{").unwrap();
    fs::write(p.with_extension("bak"), b"{").unwrap();
    assert_eq!(read_save(&p).1, SaveStatus::ReadOnly);
    assert!(write_save(&p, &second).is_err());
    assert_eq!(fs::read(&p).unwrap(), b"{");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn save_lock_survives_replacement_and_releases_on_drop() {
    let dir = std::env::temp_dir().join(format!(
        "coaster-lock-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let path = dir.join("save.json");
    let (mut d, _, session) = open_session(path.clone());
    let owner = session.unwrap();
    let first = serde_json::to_vec(&Save::from_day(&d)).unwrap();
    write_save(&owner.path, &first).unwrap();
    let (_, status, second) = open_session(path.clone());
    assert_eq!(status, SaveStatus::Busy);
    assert!(second.is_none());
    d.coins += 40;
    write_save(&path, &serde_json::to_vec(&Save::from_day(&d)).unwrap()).unwrap();
    assert_eq!(open_session(path.clone()).1, SaveStatus::Busy);
    drop(owner);
    let (latest, status, next) = open_session(path);
    assert_eq!(status, SaveStatus::Normal);
    assert_eq!(latest.coins, d.coins);
    drop(next.unwrap());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn backup_rotation_preserves_unknown_versions_and_aborts_on_archive_failure() {
    let dir = std::env::temp_dir().join(format!(
        "coaster-rotation-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let p = dir.join("save.json");
    let backup = p.with_extension("bak");
    let mut day = Day::default();
    let first = serde_json::to_vec(&Save::from_day(&day)).unwrap();
    day.coins += 20;
    let second = serde_json::to_vec(&Save::from_day(&day)).unwrap();
    for unknown in [br#"{"version":2}"#.as_slice(), b"{"] {
        write_save(&p, &first).unwrap();
        fs::write(&backup, unknown).unwrap();
        let archive = p.with_extension(format!("unreadable-{}.bak", blake3::hash(unknown)));
        fs::create_dir(&archive).unwrap();
        assert!(write_save(&p, &second).is_err());
        assert_eq!(fs::read(&p).unwrap(), first);
        assert_eq!(fs::read(&backup).unwrap(), unknown);
        fs::remove_dir(&archive).unwrap();
        write_save(&p, &second).unwrap();
        assert_eq!(fs::read(&archive).unwrap(), unknown);
        assert_eq!(fs::read(&backup).unwrap(), first);
        assert_eq!(fs::read(&p).unwrap(), second);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn interrupted_temp_slot_is_preserved_and_failed_publish_cleans_up() {
    let dir = std::env::temp_dir().join(format!(
        "coaster-tmp-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let p = dir.join("save.json");
    let stale = p.with_added_extension(format!("{}.0.tmp", std::process::id()));
    fs::write(&stale, b"old").unwrap();
    replace_file(&p, b"new").unwrap();
    assert_eq!(fs::read(&p).unwrap(), b"new");
    assert_eq!(fs::read(&stale).unwrap(), b"old");
    let blocked = dir.join("blocked");
    fs::create_dir(&blocked).unwrap();
    assert!(replace_file(&blocked, b"failed").is_err());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
    fs::remove_dir_all(dir).unwrap();
}
