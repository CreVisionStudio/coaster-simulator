use crate::locale::text as tr;
use crate::{
    day::Day,
    hud::Action,
    land::{Land, near},
    park,
    ride::Track,
    temple::OFFSET,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
// Bake order follows _decor_defs in main.gd. Theme zero is always available.
const ITEMS: [(&str, i32, f32, usize); 58] = [
    ("石像", 600, 3.0, 0),
    ("松明", 250, 1.0, 0),
    ("旗", 300, 1.0, 0),
    ("植栽", 350, 1.5, 0),
    ("ベンチ", 400, 1.0, 0),
    ("看板", 450, 1.5, 0),
    ("ランタン", 300, 1.0, 0),
    ("噴水", 1200, 5.0, 0),
    ("Crate", 250, 0.8, 0),
    ("Barrel", 300, 0.8, 0),
    ("Street lamp", 550, 1.5, 0),
    ("Flower bed", 450, 1.8, 0),
    ("Rock", 350, 1.0, 0),
    ("Stump", 250, 0.8, 0),
    ("案内柱", 400, 1.2, 0),
    ("小さなアーチ", 900, 2.5, 0),
    ("Fence", 300, 0.8, 0),
    ("パラソル", 650, 1.8, 0),
    ("トピアリー", 700, 2.2, 0),
    ("Well", 1000, 3.0, 0),
    ("Cart", 800, 2.0, 0),
    ("Balloon stand", 500, 1.6, 0),
    ("Anchor", 500, 1.8, 1),
    ("Ship's wheel", 650, 2.0, 1),
    ("Treasure chest", 900, 2.8, 1),
    ("Cannon", 1100, 3.2, 1),
    ("Pirate mast", 800, 2.6, 1),
    ("Rum barrels", 550, 1.6, 1),
    ("Snowman", 600, 2.0, 2),
    ("Snow pine", 550, 1.8, 2),
    ("そり", 650, 2.0, 2),
    ("Firewood", 350, 1.0, 2),
    ("Ice lantern", 700, 2.2, 2),
    ("スキー立て", 500, 1.6, 2),
    ("ホロ看板", 750, 2.4, 3),
    ("案内ロボット", 1100, 3.2, 3),
    ("Rocket model", 950, 2.8, 3),
    ("ネオン柱", 600, 1.9, 3),
    ("Charge pod", 550, 1.6, 3),
    ("Satellite dish", 850, 2.5, 3),
    ("Stone lantern", 700, 2.2, 4),
    ("Torii gate", 1100, 3.4, 4),
    ("Taiko drum", 850, 2.6, 4),
    ("Bamboo", 500, 1.7, 4),
    ("Lantern post", 550, 1.8, 4),
    ("Bonsai", 900, 2.7, 4),
    ("ロリポップ", 600, 2.0, 5),
    ("カップケーキ", 750, 2.4, 5),
    ("キャンディケーン", 500, 1.7, 5),
    ("グミドロップ", 450, 1.5, 5),
    ("ジンジャーブレッド", 800, 2.5, 5),
    ("アイスクリーム", 700, 2.2, 5),
    ("サボテン", 500, 1.7, 6),
    ("Hay bale", 350, 1.0, 6),
    ("Water trough", 550, 1.6, 6),
    ("指名手配看板", 650, 2.0, 6),
    ("Windmill", 1050, 3.0, 6),
    ("Horseshoe post", 600, 1.9, 6),
];
pub const PAINT: [[f32; 3]; 12] = [
    [0.78, 0.22, 0.18],
    [0.90, 0.50, 0.16],
    [0.92, 0.72, 0.18],
    [0.30, 0.62, 0.32],
    [0.14, 0.55, 0.55],
    [0.22, 0.42, 0.78],
    [0.52, 0.34, 0.72],
    [0.90, 0.54, 0.66],
    [0.94, 0.91, 0.84],
    [0.48, 0.32, 0.20],
    [0.16, 0.16, 0.18],
    [0.85, 0.64, 0.20],
];
const THEMES: [&str; 7] = [
    "遺跡", "Pirate", "Snow", "Future", "Japanese", "Candy", "Western",
];
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
struct Item {
    id: usize,
    p: [f32; 2],
    angle: f32,
    color: usize,
    size: usize,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Decor {
    items: Vec<Item>,
    levels: [usize; 2],
    unlocked: [bool; 7],
    pub themes: [usize; 2],
}
#[derive(Clone)]
pub struct Palette {
    item: Item,
    mode: usize,
    source: Option<usize>,
    pub snap: bool,
    page: usize,
    msg: &'static str,
    pub hover: Option<(Vec2, bool)>,
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            item: Item {
                size: 1,
                ..default()
            },
            mode: 0,
            source: None,
            snap: true,
            page: 0,
            msg: "",
            hover: None,
        }
    }
}
impl Decor {
    pub fn valid(&self) -> bool {
        self.items.len() <= 120
            && self.levels.iter().all(|&l| l <= 3)
            && self.themes.iter().all(|&i| i < 7)
            && self.items.iter().all(|a| {
                a.id < 58
                    && a.color <= 12
                    && a.size <= 2
                    && a.angle.is_finite()
                    && a.p.iter().all(|x| x.abs() <= 80.)
            })
    }
    pub fn bonus(&self, slot: usize) -> f32 {
        (self.items.iter().map(|a| ITEMS[a.id].2).sum::<f32>() * 0.30).min(8.)
            + self.levels[slot] as f32 * 2.
    }
    fn allowed(&self, id: usize) -> bool {
        let k = ITEMS[id].3;
        k == 0 || self.unlocked[k]
    }
    fn at(&self, p: Vec2) -> Option<usize> {
        self.items
            .iter()
            .enumerate()
            .map(|(i, a)| (i, p.distance(a.p.into())))
            .filter(|(_, d)| *d < 2.2)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
    }
    pub fn clear_second(&mut self) {
        self.levels[1] = 0;
        self.themes[1] = 0;
    }
    pub fn space(&self, p: Vec2, t: &Track, b: Option<&Track>, ignore: Option<usize>) -> bool {
        let q = p - OFFSET.xz();
        let station = |v: Vec2| {
            v.x.abs() < 13.5 && v.y > -5.5 && v.y < 19.5
                || v.x > -21. && v.x < -12. && v.y > -5. && v.y < 19.5
        };
        (p.x.abs() < 19. && p.y > -25. && p.y < 19.
            || b.is_some() && q.x.abs() < 19. && p.y > -42. && p.y < 0.)
            && !station(p)
            && !near(t, p, 2.3)
            && !b.is_some_and(|b| station(q) || near(b, q, 2.3))
            && self
                .items
                .iter()
                .enumerate()
                .all(|(i, a)| Some(i) == ignore || p.distance(a.p.into()) >= 1.3)
    }
    fn fee(&self, i: usize) -> (i32, i32) {
        if i == 0 || self.unlocked[i] {
            return (0, 8500);
        }
        let n = self.unlocked[1..].iter().filter(|v| **v).count().min(5);
        (
            (6 + n as i32).min(10),
            [0, 1000, 1500, 2500, 3500, 5000][n] * 17,
        )
    }
}
#[derive(Clone, Copy)]
pub enum Op {
    Select(usize),
    Next,
    Mode(usize),
    Color,
    Size,
    Snap,
    Upgrade(usize),
    Theme(usize, usize),
}
impl Day {
    fn custom_slot(&self, s: usize) -> bool {
        if s == 0 {
            self.office.custom.is_some()
        } else {
            self.office.temple.is_some() && self.office.temple_prefab == 0
        }
    }
    pub fn decor_op(&mut self, op: Op) {
        let level = self.level();
        if let Op::Theme(s, _) = op
            && !self.custom_slot(s)
        {
            return;
        }
        let a = &mut self.office.palette;
        let d = &mut self.office.decor;
        a.source = None;
        a.msg = "";
        match op {
            Op::Next => a.page = (a.page + 1) % 10,
            Op::Select(i) => {
                a.item.id = i;
                a.mode = 0;
                self.office.page = 11
            }
            Op::Mode(i) => a.mode = i,
            Op::Color => a.item.color = (a.item.color + 1) % 13,
            Op::Size => a.item.size = (a.item.size + 1) % 3,
            Op::Snap => a.snap = !a.snap,
            Op::Upgrade(s) => {
                if s == 1 && self.office.temple.is_none() {
                    return;
                }
                if let Some(cost) = [17000, 42500, 85000].get(d.levels[s])
                    && self.coins >= *cost
                {
                    self.coins -= *cost;
                    d.levels[s] += 1
                }
            }
            Op::Theme(s, i) => {
                let (lv, cost) = d.fee(i);
                if level >= lv && self.coins >= cost && d.themes[s] != i {
                    self.coins -= cost;
                    d.themes[s] = i;
                    d.unlocked[i] = true
                }
            }
        }
    }
    pub fn decor_rows(&self, rows: &mut Vec<(String, Option<Action>)>) {
        let en = self.office.sound.english;
        let a = &self.office.palette;
        let d = &self.office.decor;
        let mut add = |s: String, op: Option<Op>| rows.push((s, op.map(Action::Decor)));
        match self.office.page {
            12 => {
                add(
                    local_fmt!(en, "装飾　{}/10", "Decorations  {}/10", a.page + 1),
                    None,
                );
                for i in a.page * 6..((a.page + 1) * 6).min(58) {
                    let (name, cost, _, cat) = ITEMS[i];
                    let name = tr(en, name);
                    if d.allowed(i) {
                        add(
                            local_fmt!(en, "{name}　{cost} コイン", "{name}   {cost} coins"),
                            Some(Op::Select(i)),
                        )
                    } else {
                        add(
                            local_fmt!(
                                en,
                                "{name}　{}テーマ",
                                "{name}   {} theme",
                                tr(en, THEMES[cat])
                            ),
                            None,
                        )
                    }
                }
                add(tr(en, "次のページ").into(), Some(Op::Next));
            }
            13 | 14 => {
                let s = self.office.page - 13;
                add(
                    local_fmt!(
                        en,
                        "{}台目　自作コースのテーマ",
                        "Coaster {}   Custom theme",
                        s + 1
                    ),
                    None,
                );
                for (i, n) in THEMES.iter().enumerate() {
                    let n = tr(en, n);
                    let (lv, c) = d.fee(i);
                    if d.themes[s] == i {
                        add(local_fmt!(en, "{n}　選択中", "{n}   In use"), None)
                    } else {
                        add(
                            local_fmt!(en, "{n}　Lv{lv}　{c} コイン", "{n}   Lv{lv}   {c} coins"),
                            (self.custom_slot(s) && self.level() >= lv && self.coins >= c)
                                .then_some(Op::Theme(s, i)),
                        )
                    }
                }
            }
            15 => {
                for s in 0..=usize::from(self.office.temple.is_some()) {
                    let l = d.levels[s];
                    add(
                        local_fmt!(
                            en,
                            "{}台目　装飾 Lv{l}　+{:.1}",
                            "Coaster {}   Decor Lv{l}   +{:.1}",
                            s + 1,
                            d.bonus(s)
                        ),
                        None,
                    );
                    if let Some(c) = [17000, 42500, 85000].get(l) {
                        add(
                            local_fmt!(en, "強化　{c} コイン", "Upgrade   {c} coins"),
                            (self.coins >= *c).then_some(Op::Upgrade(s)),
                        );
                    }
                }
                for s in 0..=usize::from(self.office.temple.is_some()) {
                    rows.push((
                        local_fmt!(en, "{}台目　テーマ変更", "Coaster {}   Change theme", s + 1),
                        Some(Action::Page(13 + s)),
                    ))
                }
            }
            _ => {
                let (n, c, _, _) = ITEMS[a.item.id];
                let n = tr(en, n);
                add(
                    local_fmt!(
                        en,
                        "{n}　{c} コイン　{}/120",
                        "{n}   {c} coins   {}/120",
                        d.items.len()
                    ),
                    None,
                );
                for (m, n) in [
                    tr(en, "配置"),
                    tr(en, "移動"),
                    tr(en, "コピー"),
                    tr(en, "色・サイズ変更"),
                ]
                .iter()
                .enumerate()
                {
                    add(
                        format!("{}{}", if m == a.mode { "● " } else { "" }, n),
                        Some(Op::Mode(m)),
                    )
                }
                add(
                    local_fmt!(
                        en,
                        "色　{}",
                        "Color   {}",
                        [
                            tr(en, "標準"),
                            tr(en, "赤"),
                            tr(en, "オレンジ"),
                            tr(en, "黄"),
                            tr(en, "緑"),
                            tr(en, "青緑"),
                            tr(en, "青"),
                            tr(en, "紫"),
                            tr(en, "桃"),
                            tr(en, "白"),
                            tr(en, "ブラウン"),
                            tr(en, "ブラック"),
                            tr(en, "金")
                        ][a.item.color]
                    ),
                    Some(Op::Color),
                );
                add(
                    local_fmt!(en, "サイズ　{}%", "Size   {}%", [80, 100, 125][a.item.size]),
                    Some(Op::Size),
                );
                add(
                    local_fmt!(
                        en,
                        "スナップ {}　R 回転 {:.0}度",
                        "Snap {}   R  Rotate {:.0} deg",
                        if a.snap { "ON" } else { "OFF" },
                        a.item.angle.to_degrees()
                    ),
                    Some(Op::Snap),
                );
                if !a.msg.is_empty() {
                    add(tr(en, a.msg).into(), None)
                }
                rows.push((tr(en, "装飾を選択").into(), Some(Action::Page(12))));
                rows.push((tr(en, "強化・テーマ").into(), Some(Action::Page(15))));
                rows.push((tr(en, "地形編集").into(), Some(Action::Page(10))));
                return;
            }
        }
        rows.push((tr(en, "装飾に戻る").into(), Some(Action::Page(11))));
    }
    pub fn decorate(&mut self, p: Vec2, remove: bool, t: &Track, b: Option<&Track>) {
        let a = &mut self.office.palette;
        let d = &mut self.office.decor;
        let hit = d.at(p);
        a.msg = "";
        if remove {
            if let Some(i) = hit {
                self.coins += ITEMS[d.items.remove(i).id].1 / 2;
            }
            a.source = None;
            return;
        }
        if a.mode == 3 {
            if let Some(i) = hit {
                d.items[i].color = a.item.color;
                d.items[i].size = a.item.size
            }
            return;
        }
        if a.mode != 0 && a.source.is_none() {
            a.source = hit;
            a.msg = if hit.is_some() {
                "次の場所を選択"
            } else {
                "装飾を選択"
            };
            return;
        }
        let src = a.source.take();
        if !d.space(p, t, b, src.filter(|_| a.mode == 1)) {
            a.msg = "ここには配置できません";
            return;
        }
        if a.mode == 1
            && let Some(i) = src
        {
            d.items[i].p = p.into();
            d.items[i].angle = a.item.angle;
            return;
        }
        let mut it = src.map_or(a.item, |i| d.items[i]);
        it.p = p.into();
        let cost = ITEMS[it.id].1;
        if d.items.len() >= 120 || !d.allowed(it.id) || self.coins < cost {
            a.msg = "上限・コイン・テーマを確認";
            return;
        }
        self.coins -= cost;
        d.items.push(it)
    }
}
impl Palette {
    pub fn denied(&self) -> bool {
        matches!(
            self.msg,
            "ここには配置できません" | "上限・コイン・テーマを確認"
        )
    }
    pub fn rotate(&mut self) {
        self.item.angle = (self.item.angle + if self.snap { 15f32 } else { 5f32 }.to_radians())
            % std::f32::consts::TAU
    }
}
impl Day {
    pub fn preview_decor(&mut self, p: Vec2, t: &Track, b: Option<&Track>) {
        let a = &mut self.office.palette;
        let ok = self
            .office
            .decor
            .space(p, t, b, a.source.filter(|_| a.mode == 1));
        a.hover = Some((p, ok));
    }
}
#[derive(Resource)]
pub struct Library(pub Vec<Vec<(Handle<Mesh>, Handle<StandardMaterial>)>>);
impl Default for Library {
    fn default() -> Self {
        Self(vec![vec![]; ITEMS.len() * 3 + 12])
    }
}
#[derive(Component)]
pub struct Ruins(pub usize);
#[derive(Component)]
pub struct Placed;
#[derive(Component)]
pub struct Preview;
fn transform(item: Item, land: &Land) -> Transform {
    Transform::from_xyz(item.p[0], land.height(item.p.into()), item.p[1])
        .with_rotation(Quat::from_rotation_y(item.angle))
        .with_scale(Vec3::splat([0.8, 1., 1.25][item.size]))
}
#[derive(Default)]
pub struct Cache {
    items: Vec<Item>,
    themes: [usize; 2],
    land: Land,
    preview: Option<(Item, bool)>,
    ghost: Vec<Handle<StandardMaterial>>,
}
pub fn render(
    mut courses: ResMut<park::CourseCache>,
    d: Res<Day>,
    mut commands: Commands,
    lib: Option<Res<Library>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Local<Cache>,
    placed: Query<Entity, With<Placed>>,
    mut ruins: Query<(&Ruins, &mut Visibility)>,
    mut previews: Query<(Entity, &mut Transform), With<Preview>>,
) {
    let o = &d.office;
    let scene = &o.decor;
    let a = &o.palette;
    for (r, mut vis) in &mut ruins {
        let v = if scene.themes[r.0] == 0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != v {
            *vis = v
        }
    }
    let Some(lib) = lib else {
        if o.page == 11 || !scene.items.is_empty() || scene.themes != [0; 2] {
            park::load(
                &mut courses,
                "data/park7.bin",
                park::Layer::Decor,
                &mut commands,
                &mut meshes,
                &mut materials,
                &mut images,
            );
        }
        return;
    };
    if cache.items != scene.items || cache.themes != scene.themes || cache.land != o.land {
        for e in &placed {
            commands.entity(e).despawn();
        }
        cache.items.clone_from(&scene.items);
        cache.themes = scene.themes;
        cache.land = o.land.clone();
        for (s, &theme) in scene.themes.iter().enumerate() {
            if theme > 0 {
                for (m, mat) in &lib.0[ITEMS.len() * 3 + s * 6 + theme - 1] {
                    commands.spawn((Placed, Mesh3d(m.clone()), MeshMaterial3d(mat.clone())));
                }
            }
        }
        for &it in &scene.items {
            let xf = transform(it, &o.land);
            for (m, mat) in &lib.0[it.id * 3 + usize::from(it.color != 0)] {
                commands.spawn((Placed, xf, Mesh3d(m.clone()), MeshMaterial3d(mat.clone())));
            }
            if it.color > 0 {
                let [r, g, b] = PAINT[it.color - 1];
                for (m, mat) in &lib.0[it.id * 3 + 2] {
                    let mut paint = materials.get(mat).unwrap().clone();
                    paint.base_color = Color::srgb(r, g, b);
                    commands.spawn((
                        Placed,
                        xf,
                        Mesh3d(m.clone()),
                        MeshMaterial3d(materials.add(paint)),
                    ));
                }
            }
        }
    }
    let hover = a.hover.filter(|_| o.page == 11 && a.mode != 3);
    let key = hover.map(|(_, ok)| {
        (
            a.source
                .and_then(|i| scene.items.get(i))
                .copied()
                .unwrap_or(a.item),
            ok,
        )
    });
    if key == cache.preview {
        if let Some((mut it, _)) = key {
            it.p = hover.unwrap().0.into();
            for (_, mut xf) in &mut previews {
                *xf = transform(it, &o.land);
            }
        }
        return;
    }
    for (e, _) in &mut previews {
        commands.entity(e).despawn();
    }
    cache.preview = key;
    if let Some((mut it, ok)) = key {
        it.p = hover.unwrap().0.into();
        if cache.ghost.is_empty() {
            for color in [
                Color::srgba(0.92, 0.30, 0.24, 0.55),
                Color::srgba(0.35, 0.90, 0.40, 0.55),
            ] {
                cache.ghost.push(materials.add(StandardMaterial {
                    base_color: color,
                    alpha_mode: AlphaMode::Blend,
                    unlit: true,
                    ..default()
                }));
            }
        }
        for (m, _) in &lib.0[it.id * 3] {
            commands.spawn((
                Preview,
                transform(it, &o.land),
                Mesh3d(m.clone()),
                MeshMaterial3d(cache.ghost[usize::from(ok)].clone()),
            ));
        }
    }
}
pub fn check(d: &mut Day, t: &Track) {
    d.phase = crate::day::Phase::Management;
    d.office.page = 11;
    d.coins = 10000;
    if std::env::var_os("CHECK_THEME").is_some() {
        d.add_rep(1100., false);
        d.office.custom = Some(crate::course::Plan::preset(1));
        d.decor_op(Op::Theme(0, 1));
        d.office.tools.height = 32.;
        d.office.tools.focus = Vec3::new(6., 0., -9.);
        d.office.page = 13;
        return;
    }
    d.office.tools.focus = Vec3::new(6., 0., -12.);
    d.office.tools.height = 14.;
    for (i, x, z) in [
        (0, 0., -10.),
        (2, 3., -12.),
        (4, 6., -10.),
        (6, 9., -12.),
        (7, 12., -10.),
    ] {
        d.decor_op(Op::Select(i));
        if i == 2 {
            d.decor_op(Op::Color)
        }
        d.decorate(Vec2::new(x, z), false, t, None);
    }
}
#[test]
fn place_move_copy_remove() {
    let mut d = Day::default();
    let t = Track::default();
    let click = |d: &mut Day, x| d.decorate(Vec2::new(x, -10.), false, &t, None);
    d.coins = 1200;
    d.decorate(Vec2::ZERO, false, &t, None);
    assert_eq!(d.coins, 1200);
    click(&mut d, 0.);
    click(&mut d, 0.);
    assert_eq!(d.coins, 600);
    d.decor_op(Op::Mode(1));
    click(&mut d, 0.);
    click(&mut d, 4.);
    assert_eq!(d.office.decor.items[0].p, [4., -10.]);
    d.decor_op(Op::Mode(2));
    click(&mut d, 4.);
    click(&mut d, 8.);
    assert_eq!(d.coins, 0);
    d.decorate(Vec2::new(8., -10.), true, &t, None);
    assert_eq!(d.coins, 300);
    assert_eq!(d.office.decor.items.len(), 1);
    let restored: Decor =
        serde_json::from_str(&serde_json::to_string(&d.office.decor).unwrap()).unwrap();
    assert!(restored.valid());
    assert!((restored.bonus(0) - 0.9).abs() < 0.001)
}
#[test]
fn custom_theme_and_upgrades() {
    let mut d = Day::default();
    d.add_rep(1100., false);
    d.decor_op(Op::Theme(0, 1));
    assert!(!d.office.decor.allowed(22));
    d.office.custom = Some(crate::course::Plan::preset(1));
    d.decor_op(Op::Theme(0, 1));
    assert!(d.office.decor.allowed(22));
    assert_eq!(d.coins, 800);
    d.coins = 100000;
    d.decor_op(Op::Theme(0, 2));
    assert_eq!(d.office.decor.themes[0], 1);
    d.decor_op(Op::Upgrade(0));
    assert_eq!(d.office.decor.bonus(0), 2.);
    assert_eq!(d.coins, 83000)
}

// Screenshot-only contact sheets use the same packed meshes as the editor.
pub fn catalog_load(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    park::load(
        &mut park::CourseCache::default(),
        "data/park7.bin",
        park::Layer::Decor,
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
    );
}
pub fn catalog_view(
    lib: Res<Library>,
    meshes: Res<Assets<Mesh>>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut clear: ResMut<ClearColor>,
) {
    use bevy::mesh::VertexAttributeValues;
    let first: usize = std::env::var("CHECK_CATALOG").unwrap().parse().unwrap();
    assert!(first < ITEMS.len());
    clear.0 = Color::srgb_u8(56, 67, 75);
    commands.spawn((
        Camera3d::default(),
        bevy::core_pipeline::tonemapping::Tonemapping::ReinhardLuminance,
        crate::light::reflections(&mut images),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                viewport_height: 6.,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0., 0., 12.),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 17500.,
            color: Color::srgb(1., 0.91, 0.79),
            ..default()
        },
        Transform::from_xyz(-4., 7., 4.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let rot = Quat::from_rotation_x(0.24) * Quat::from_rotation_y(-0.38);
    for (i, id) in (first..ITEMS.len().min(first + 12)).enumerate() {
        let parts = &lib.0[id * 3];
        let (mut min, mut max) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for (mesh, _) in parts {
            let Some(VertexAttributeValues::Float32x3(points)) = meshes
                .get(mesh)
                .unwrap()
                .attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!()
            };
            for p in points {
                let q = rot * Vec3::from(*p);
                min = min.min(q);
                max = max.max(q);
            }
        }
        let span = max - min;
        let scale = (2.44 / span.x).min(1.86 / span.y);
        assert!(scale.is_finite() && scale > 0.);
        let center = Vec3::new((i % 4) as f32 * 2.66 - 3.99, 2. - (i / 4) as f32 * 2., 0.);
        let xf = Transform::from_translation(center - (min + max) * 0.5 * scale)
            .with_rotation(rot)
            .with_scale(Vec3::splat(scale));
        for (mesh, mat) in parts {
            commands.spawn((xf, Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone())));
        }
    }
}
