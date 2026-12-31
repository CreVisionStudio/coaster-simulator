use crate::locale::text as tr;
use crate::{
    course::Plan,
    day::{Day, Phase},
    hud::Action,
    ride::{Ride, Track, approach},
    walk::Walker,
};
use bevy::prelude::*;
#[derive(Clone, Copy)]
pub enum Edit {
    Mode,
    Panel(Option<usize>),
    Append(usize),
    Undo,
    Clear,
    Preset(usize),
    Catalogue(Option<usize>),
    Place(usize),
    Delete(usize),
    Open,
    Temple,
    Cancel,
    Insert,
    Remove,
    Height(f32),
    Material,
    Test,
    Apply,
}
#[derive(Default)]
pub struct Trial {
    slow_inversion: bool,
    distance: f32,
    v: f32,
    max_v: f32,
    g: f32,
    stall: f32,
    done: bool,
    passed: bool,
}
pub struct Editor {
    parts: Vec<usize>,
    assembly: bool,
    panel: Option<usize>,
    page: Option<usize>,
    pub temple: bool,
    pub plan: Plan,
    selected: usize,
    drag: bool,
    trial: Option<Trial>,
    pub cost: i32,
    pub charge: i32,
}
impl Day {
    pub fn temple_allowed(&self) -> bool {
        self.level() >= 6
            && (self.office.temple.is_some() || self.office.levels[..3].iter().all(|n| *n > 0))
    }

    pub fn edit(&mut self, op: Edit) {
        if self.phase != Phase::Management || self.level() < 6 {
            return;
        }
        let temple = matches!(op, Edit::Temple);
        if temple && !self.temple_allowed() {
            return;
        }
        if temple || matches!(op, Edit::Open) {
            let plan = if temple {
                self.office
                    .temple
                    .clone()
                    .unwrap_or_else(|| Plan::preset(1))
            } else {
                self.office
                    .custom
                    .clone()
                    .unwrap_or_else(|| Plan::preset(self.office.prefab))
            };
            if temple
                && self.office.temple.is_none()
                && self.coins < plan.bake().cost(plan.steel) + 76500
            {
                return;
            }
            self.editor = Some(Editor {
                parts: vec![],
                assembly: false,
                panel: None,
                page: None,
                temple,
                plan,
                selected: 0,
                drag: false,
                trial: None,
                cost: 0,
                charge: 0,
            });
        }
        let level = self.level();
        let Some(e) = self.editor.as_mut() else {
            return;
        };
        let i = e.selected;
        let pts = &mut e.plan.pts;
        match op {
            Edit::Mode => {
                e.assembly = !e.assembly;
                e.drag = false;
                if e.assembly {
                    if e.parts.is_empty() {
                        e.parts = crate::parts::START.to_vec()
                    }
                    e.plan = crate::parts::compose(&e.parts, e.plan.steel);
                    e.selected = 0;
                }
            }
            Edit::Panel(p) => {
                e.panel = p;
                return;
            }
            Edit::Preset(id) => {
                e.plan = crate::parts::preset(id, e.plan.steel);
                e.panel = None;
                e.selected = 0;
            }
            Edit::Clear | Edit::Undo | Edit::Append(_) if e.assembly => {
                if let Edit::Append(id) = op {
                    if id >= 14
                        || e.parts.len() >= 18
                        || crate::parts::feature(id).is_some_and(|n| {
                            let x = &crate::elements::DEFS[n];
                            x.level > level || x.steel && !e.plan.steel
                        })
                    {
                        return;
                    }
                    e.parts.push(id);
                } else {
                    if matches!(op, Edit::Clear) {
                        e.parts.clear();
                    } else {
                        e.parts.pop();
                    }
                }
                e.plan = crate::parts::compose(&e.parts, e.plan.steel);
                e.selected = e.plan.pts.len().saturating_sub(5);
            }

            Edit::Catalogue(p) => {
                e.page = p;
                return;
            }
            Edit::Place(id) => {
                let Some(def) = crate::elements::DEFS.get(id) else {
                    return;
                };
                if i == 0
                    || def.level > level
                    || (def.steel && !e.plan.steel)
                    || e.plan.features.len() >= 8
                    || e.plan.features.iter().filter(|x| x.seg == i).count() >= 2
                {
                    return;
                }
                e.plan
                    .features
                    .push(crate::elements::Placement { seg: i, id });
            }
            Edit::Delete(n) => {
                if n >= e.plan.features.len() {
                    return;
                }
                e.plan.features.remove(n);
            }

            Edit::Cancel => {
                self.editor = None;
                return;
            }
            Edit::Apply => {
                if e.trial.as_ref().is_some_and(|t| t.passed) && self.coins >= e.charge {
                    self.coins -= e.charge;
                    if e.temple {
                        self.office.temple_prefab = 0;
                        self.office.temple_cost = e.cost
                            + if self.office.temple.is_none() {
                                76500
                            } else {
                                0
                            };
                        self.office.temple = Some(e.plan.clone());
                        self.office.temple_basis = e.cost;
                    } else {
                        self.office.custom = Some(e.plan.clone());
                        self.office.basis = e.cost;
                    }
                    self.editor = None;
                }
                return;
            }
            Edit::Insert if pts.len() < 24 => {
                let b = pts.get(i + 1).copied().unwrap_or([-13., 3.3, 0.]);
                pts.insert(
                    i + 1,
                    Vec3::from(pts[i]).lerp(Vec3::from(b), 0.5).to_array(),
                );
                for f in &mut e.plan.features {
                    if f.seg > i {
                        f.seg += 1
                    }
                }
                e.selected += 1;
            }
            Edit::Remove if i > 3 && pts.len() > 8 => {
                pts.remove(i);
                e.plan.features.retain(|x| x.seg != i);
                for f in &mut e.plan.features {
                    if f.seg > i {
                        f.seg -= 1
                    }
                }
                e.selected -= 1;
            }
            Edit::Material
                if !e
                    .plan
                    .features
                    .iter()
                    .any(|f| crate::elements::DEFS[f.id].steel) =>
            {
                e.plan.steel = !e.plan.steel
            }
            Edit::Height(dy) => pts[i][1] = (pts[i][1] + dy).clamp(3.2, 21.),
            Edit::Test if e.plan.valid() => {
                e.trial = Some(Trial::default());
                return;
            }
            _ => {}
        }
        self.requote()
    }
    fn requote(&mut self) {
        let e = self.editor.as_mut().unwrap();
        e.trial = None;
        e.cost = e.plan.bake().cost(e.plan.steel);
        let diff = e.cost
            - if e.temple {
                self.office.temple_basis
            } else {
                self.office.basis
            };
        e.charge = if e.temple && self.office.temple.is_none() {
            e.cost + 76500
        } else if e.temple && self.office.temple_prefab > 0 {
            e.cost - self.office.temple_cost / 2
        } else if !e.temple && self.office.custom.is_none() {
            e.cost - crate::office::COURSE_COST[self.office.prefab] * 17 / 2
        } else if diff < 0 {
            diff / 2
        } else {
            diff
        };
    }
}
impl Trial {
    fn advance(&mut self, track: &Track, steel: bool, dt: f32) {
        if self.done {
            return;
        }
        let s = self.distance;
        let remain = track.length - s;
        let mut target = if s < track.start {
            3.2
        } else if s < track.end {
            2.6
        } else {
            (2. * 9.8 * 0.55 * (track.top + 0.2 - track.pose(s).translation.y) + 9.)
                .max(0.)
                .sqrt()
        };
        if remain < 16. {
            target = target.min((remain * 0.3).max(0.9))
        }
        if remain >= 16. && s >= track.end {
            target = track.speed_target(s, target);
        }
        self.v = approach(self.v, target, dt * 4.5);
        let angle = track
            .pose(s - 1.2)
            .forward()
            .angle_between(*track.pose(s + 1.2).forward());
        self.g = self.g.max(1. + self.v * self.v * angle / (2.4 * 9.8));
        if self.v < 5.
            && track
                .spans
                .iter()
                .any(|z| s >= z.start && s <= z.end && crate::elements::DEFS[z.id].inversion())
        {
            self.slow_inversion = true
        }
        self.max_v = self.max_v.max(self.v);
        if s > track.end && remain > 6. && self.v < 0.8 {
            self.stall += dt
        }
        self.distance += self.v * dt;
        if self.stall > 2. || self.distance >= track.length - 0.6 {
            self.done = true;
            self.passed = !self.slow_inversion
                && self.stall <= 2.
                && self.g <= if steel { 6.5 } else { 5.5 }
                && self.max_v <= if steel { 22. } else { 17. };
        }
    }
}
impl Editor {
    pub fn rows(&self, en: bool, coins: i32, level: i32) -> Vec<(String, Option<Action>)> {
        let mut rows = vec![];
        let i = self.selected;
        let p = self.plan.pts[i];
        let mut row = |label: String, op: Option<Edit>| rows.push((label, op.map(Action::Edit)));
        if let Some(page) = self.panel {
            if self.assembly {
                row(
                    local_fmt!(
                        en,
                        "パーツ追加　{} / 18",
                        "Add parts  {} / 18",
                        self.parts.len()
                    ),
                    None,
                );
                for (id, name) in crate::parts::NAMES
                    .iter()
                    .enumerate()
                    .skip(page * 7)
                    .take(7)
                {
                    let name = tr(en, name);
                    let lock = crate::parts::feature(id)
                        .map(|n| &crate::elements::DEFS[n])
                        .map_or(String::new(), |x| {
                            if x.level > level {
                                format!("Lv{}", x.level)
                            } else if x.steel && !self.plan.steel {
                                tr(en, "スチールのみ").into()
                            } else {
                                String::new()
                            }
                        });
                    row(
                        format!("{name}　{lock}"),
                        (lock.is_empty() && self.parts.len() < 18).then_some(Edit::Append(id)),
                    );
                }
                row(
                    local_fmt!(en, "次のページ　{}/2", "Next page  {}/2", page + 1),
                    Some(Edit::Panel(Some(1 - page))),
                );
                row(
                    tr(en, "1つ戻す").into(),
                    (!self.parts.is_empty()).then_some(Edit::Undo),
                );
                row(
                    tr(en, "最初から").into(),
                    (!self.parts.is_empty()).then_some(Edit::Clear),
                );
            } else {
                row(tr(en, "プリセット").into(), None);
                for (id, name) in [tr(en, "丘"), tr(en, "カーブ"), tr(en, "ドロップ")]
                    .iter()
                    .enumerate()
                {
                    row(name.to_string(), Some(Edit::Preset(id)))
                }
            }
            row(tr(en, "編集に戻る").into(), Some(Edit::Panel(None)));
            return rows;
        }
        if let Some(page) = self.page {
            let defs = crate::elements::DEFS;
            row(
                local_fmt!(
                    en,
                    "ギミック　点 {}　合計 {}/8",
                    "Elements  Point {}  Total {}/8",
                    i + 1,
                    self.plan.features.len()
                ),
                None,
            );
            if page == 4 {
                for (n, x) in self.plan.features.iter().enumerate() {
                    row(
                        local_fmt!(
                            en,
                            "点 {}　{}を外す",
                            "Point {}  Remove {}",
                            x.seg + 1,
                            tr(en, defs[x.id].name)
                        ),
                        Some(Edit::Delete(n)),
                    )
                }
                row(
                    tr(en, "追加メニュー").into(),
                    Some(Edit::Catalogue(Some(0))),
                );
            } else {
                let room = i > 0
                    && self.plan.features.len() < 8
                    && self.plan.features.iter().filter(|x| x.seg == i).count() < 2;
                row(
                    if i == 0 {
                        tr(en, "2点目以降を選択してください")
                    } else if !room {
                        tr(en, "配置上限です")
                    } else {
                        tr(en, "選択中の点から次の点まで")
                    }
                    .into(),
                    None,
                );
                for (n, x) in defs.iter().enumerate().skip(page * 6).take(6) {
                    let lock = if x.level > level {
                        format!("Lv{}", x.level)
                    } else if x.steel && !self.plan.steel {
                        tr(en, "スチールのみ").into()
                    } else {
                        String::new()
                    };
                    row(
                        format!("{}　{} {}", tr(en, x.name), x.fee, lock),
                        (room && lock.is_empty()).then_some(Edit::Place(n)),
                    );
                }
                row(
                    local_fmt!(en, "次のページ　{}/4", "Next page  {}/4", page + 1),
                    Some(Edit::Catalogue(Some((page + 1) % 4))),
                );
                row(
                    tr(en, "配置済みを確認").into(),
                    Some(Edit::Catalogue(Some(4))),
                );
            }
            row(tr(en, "編集に戻る").into(), Some(Edit::Catalogue(None)));
            return rows;
        }
        row(
            local_fmt!(
                en,
                "ギミック　{} / 8",
                "Elements  {} / 8",
                self.plan.features.len()
            ),
            Some(Edit::Catalogue(Some(0))),
        );
        row(
            format!(
                "{}　{}",
                if self.temple {
                    tr(en, "神殿トロッコ")
                } else {
                    tr(en, "自作コース")
                },
                if self.assembly {
                    tr(en, "点編集へ")
                } else {
                    tr(en, "パーツ編集へ")
                }
            ),
            Some(Edit::Mode),
        );
        if self.assembly {
            row(
                local_fmt!(
                    en,
                    "パーツを追加　{} / 18",
                    "Add parts  {} / 18",
                    self.parts.len()
                ),
                Some(Edit::Panel(Some(0))),
            );
            row(
                local_fmt!(
                    en,
                    "最後のパーツ　{}",
                    "Last part  {}",
                    self.parts
                        .last()
                        .map_or(tr(en, "なし"), |i| tr(en, crate::parts::NAMES[*i]))
                ),
                None,
            );
            row(
                tr(en, "1つ戻す").into(),
                (!self.parts.is_empty()).then_some(Edit::Undo),
            );
        } else {
            row(tr(en, "プリセット").into(), Some(Edit::Panel(Some(0))));
            row(
                local_fmt!(
                    en,
                    "点 {}/{}　高さ {:.1} m",
                    "Point {}/{}   Height {:.1} m",
                    i + 1,
                    self.plan.pts.len(),
                    p[1]
                ),
                None,
            );
            row(tr(en, "高さ ＋0.5 m").into(), Some(Edit::Height(0.5)));
            row(tr(en, "高さ −0.5 m").into(), Some(Edit::Height(-0.5)));
            row(
                tr(en, "選択点の後に追加").into(),
                (self.plan.pts.len() < 24).then_some(Edit::Insert),
            );
            row(
                tr(en, "選択点を取り除く").into(),
                (i > 3 && self.plan.pts.len() > 8).then_some(Edit::Remove),
            );
        }
        row(
            local_fmt!(
                en,
                "レール変更　{}",
                "Rail material  {}",
                if self.plan.steel {
                    tr(en, "スチール")
                } else {
                    tr(en, "木")
                }
            ),
            Some(Edit::Material),
        );
        row(
            local_fmt!(
                en,
                "建設費　{} コイン　{}",
                "Build  {} coins  {}",
                self.charge,
                if self.charge > coins {
                    tr(en, "コイン不足")
                } else {
                    ""
                }
            ),
            None,
        );
        let mut pass = false;
        let status = if !(8..=24).contains(&self.plan.pts.len()) {
            tr(en, "点は8-24個にしてください").into()
        } else if self.plan.features.iter().any(|x| x.seg == 0) {
            tr(en, "最初の点には配置できません").into()
        } else if self.plan.features.len() > 8 {
            tr(en, "ギミックは8個までです").into()
        } else if !self.plan.valid() {
            tr(en, "高さ上限または点の距離を確認").into()
        } else if let Some(t) = &self.trial {
            pass = t.passed;
            format!(
                "{}　{:.1} km/h　{:.2} G",
                if !t.done {
                    tr(en, "試走中")
                } else if pass {
                    tr(en, "合格")
                } else {
                    tr(en, "不合格")
                },
                t.max_v * 3.6,
                t.g
            )
        } else {
            tr(en, "建設前に試走してください").into()
        };
        row(status, None);
        row(
            tr(en, "試走").into(),
            self.plan.valid().then_some(Edit::Test),
        );
        row(
            tr(en, "建設を確定").into(),
            (pass && self.charge <= coins).then_some(Edit::Apply),
        );
        row(tr(en, "キャンセル").into(), Some(Edit::Cancel));
        rows
    }
}
#[derive(Component)]
pub struct Marker;

pub struct MarkerPool {
    sphere: Mesh3d,
    paints: [MeshMaterial3d<StandardMaterial>; 2],
    points: Vec<(Entity, Vec3, bool)>,
}

impl MarkerPool {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            sphere: Mesh3d(meshes.add(Sphere::new(0.57))),
            paints: [Color::srgb(0.15, 0.95, 1.), Color::srgb(1., 0.38, 0.03)].map(|base_color| {
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color,
                    unlit: true,
                    ..default()
                }))
            }),
            points: Vec::new(),
        }
    }

    fn sync(&mut self, commands: &mut Commands, pts: &[[f32; 3]], selected: usize, offset: Vec3) {
        while self.points.len() > pts.len() {
            commands.entity(self.points.pop().unwrap().0).despawn();
        }
        for (i, p) in pts.iter().enumerate() {
            let pos = offset + Vec3::from(*p) + Vec3::Y * 0.4;
            let active = i == selected;
            let paint = &self.paints[usize::from(active)];
            if let Some((entity, old, highlighted)) = self.points.get_mut(i) {
                if *old != pos {
                    commands
                        .entity(*entity)
                        .insert(Transform::from_translation(pos));
                    *old = pos;
                }
                if *highlighted != active {
                    commands.entity(*entity).insert(paint.clone());
                    *highlighted = active;
                }
            } else {
                let entity = commands
                    .spawn((
                        Marker,
                        self.sphere.clone(),
                        paint.clone(),
                        Transform::from_translation(pos),
                    ))
                    .id();
                self.points.push((entity, pos, active));
            }
        }
    }
}

// Filter after choosing the active pointer. A finger over the panel must
// never fall back to a stale mouse position on the track.
fn canvas_pointer(touch: Option<Vec2>, cursor: Option<Vec2>, size: Vec2) -> Option<Vec2> {
    touch
        .or(cursor)
        .filter(|p| p.x >= 0. && p.x < size.x - 420. && p.y >= 0. && p.y < size.y)
}

#[test]
fn course_drag_stays_on_canvas() {
    let size = Vec2::new(1280., 720.);
    let cursor = Some(Vec2::new(500., 240.));
    let edge = Some(Vec2::new(859., 719.));
    assert_eq!(canvas_pointer(edge, cursor, size), edge);
    assert_eq!(canvas_pointer(None, cursor, size), cursor);
    for p in [
        Vec2::new(860., 100.),
        Vec2::new(-1., 0.),
        Vec2::new(500., 720.),
        Vec2::new(500., -1.),
    ] {
        assert_eq!(canvas_pointer(Some(p), cursor, size), None);
        assert_eq!(canvas_pointer(None, Some(p), size), None);
    }
}

pub fn update(
    pad: Res<crate::touch::Pad>,
    mut temple: ResMut<crate::temple::Temple>,
    mut d: ResMut<Day>,
    mut ride: ResMut<Ride>,
    track: Res<Track>,
    mut camera: Single<(&Camera, &mut Transform), With<Camera3d>>,
    window: Single<&Window>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    walker: Res<Walker>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut markers: Local<Option<MarkerPool>>,
    mut last: Local<Option<(Plan, usize)>>,
) {
    if d.editor.is_none() {
        if last.take().is_some() {
            if let Some(pool) = markers.as_mut() {
                pool.sync(&mut commands, &[], 0, Vec3::ZERO);
            }
            *camera.1 = walker.view();
            ride.distance = 0.;
        }
        return;
    }
    let e = d.editor.as_mut().unwrap();
    let offset = if e.temple {
        crate::temple::OFFSET
    } else {
        Vec3::ZERO
    };
    let focus = offset + Vec3::new(13., 0., -12.);
    *camera.1 =
        Transform::from_translation(focus + Vec3::new(0., 47., 14.)).looking_at(focus, Vec3::Y);
    let world = GlobalTransform::from(*camera.1);
    if keys.just_pressed(KeyCode::Escape) {
        d.editor = None;
        return;
    }
    if !buttons.pressed(MouseButton::Left) && pad.edit.is_none() {
        e.drag = false
    }
    if let Some(mouse) = canvas_pointer(pad.edit, window.cursor_position(), window.size()) {
        if buttons.just_pressed(MouseButton::Left) || pad.start {
            e.drag = false;
            let mut best = 24.;
            for (i, p) in e.plan.pts.iter().enumerate() {
                if let Some(pos) = crate::render::world_to_window(
                    camera.0,
                    &world,
                    offset + Vec3::from(*p),
                    window.size(),
                ) {
                    let dist = mouse.distance(pos);
                    if dist < best {
                        best = dist;
                        e.selected = i;
                        e.drag = !e.assembly
                    }
                }
            }
        } else if e.drag
            && let Ok(ray) = camera.0.viewport_to_world(
                &world,
                crate::render::window_to_viewport(camera.0, mouse, window.size()),
            )
        {
            let p = &mut e.plan.pts[e.selected];
            let pt = ray.get_point((p[1] - ray.origin.y) / ray.direction.y) - offset;
            p[0] = pt.x.clamp(-25., 25.);
            p[2] = pt.z.clamp(-32., -2.5);
        }
    }
    let changed = last.as_ref().is_none_or(|(p, _)| p != &e.plan);
    if changed || last.as_ref().is_none_or(|(_, i)| *i != e.selected) {
        markers
            .get_or_insert_with(|| MarkerPool::new(&mut meshes, &mut materials))
            .sync(&mut commands, &e.plan.pts, e.selected, offset);
        *last = Some((e.plan.clone(), e.selected));
        if changed {
            d.requote();
            ride.distance = 0.;
            return;
        }
    }
    ride.distance = 0.;
    temple.ride.distance = 0.;
    if let Some(t) = &mut e.trial {
        let steps = (time.delta_secs() * 120.).ceil().max(1.) as usize;
        for _ in 0..steps {
            t.advance(
                if e.temple {
                    temple.track.as_ref().unwrap()
                } else {
                    &track
                },
                e.plan.steel,
                time.delta_secs() / steps as f32,
            )
        }
        if !t.done {
            if e.temple {
                temple.ride.distance = t.distance
            } else {
                ride.distance = t.distance;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn manager() -> Day {
        let mut d = Day::default();
        d.phase = Phase::Management;
        d.coins = 400000;
        d.add_rep(1100., false);
        d.edit(Edit::Open);
        d
    }
    fn run(d: &mut Day) {
        let mut t = Track::default();
        t.install(d.editor.as_ref().unwrap().plan.bake());
        assert!(t.pose(0.).translation.distance(Vec3::new(0., 3.3, 0.)) < 0.01);
        d.edit(Edit::Test);
        let e = d.editor.as_mut().unwrap();
        let test = e.trial.as_mut().unwrap();
        for _ in 0..15000 {
            test.advance(&t, e.plan.steel, 1. / 120.);
        }
        assert!(test.passed, "{} G at {}m/s", test.g, test.max_v);
    }
    #[test]
    fn edits_invalidate_and_cancel() {
        let mut d = manager();
        d.edit(Edit::Apply);
        assert!(d.office.custom.is_none());
        run(&mut d);
        d.edit(Edit::Height(0.5));
        d.edit(Edit::Apply);
        assert!(d.office.custom.is_none());
        d.edit(Edit::Cancel);
        assert_eq!(d.coins, 400000);
    }
    #[test]
    fn charge_once_and_reopen() {
        let mut d = manager();
        run(&mut d);
        let fee = d.editor.as_ref().unwrap().charge;
        d.edit(Edit::Apply);
        assert_eq!(d.coins, 400000 - fee);
        d.edit(Edit::Open);
        assert_eq!(d.editor.unwrap().charge, 0)
    }
    #[test]
    fn material_and_point_limits() {
        let mut d = manager();
        d.edit(Edit::Remove);
        assert_eq!(d.editor.as_ref().unwrap().plan.pts.len(), 13);
        for _ in 0..15 {
            d.edit(Edit::Insert)
        }
        assert_eq!(d.editor.unwrap().plan.pts.len(), 24);
        let mut p = Plan::preset(5);
        p.steel = false;
        assert!(!p.valid());
    }
}
#[test]
fn temple_requires_automation_and_charges_once() {
    let mut d = Day::default();
    d.phase = Phase::Management;
    d.add_rep(1100., false);
    d.coins = crate::temple::initial_price();
    d.edit(Edit::Temple);
    assert!(d.editor.is_none());
    d.office.levels[..3].fill(1);
    d.edit(Edit::Temple);
    assert_eq!(d.editor.as_ref().unwrap().charge, d.coins);
    d.editor.as_mut().unwrap().trial = Some(Trial {
        passed: true,
        done: true,
        ..default()
    });
    d.edit(Edit::Apply);
    assert_eq!(d.coins, 0);
    assert!(d.office.custom.is_none() && d.office.temple.is_some());
    d.edit(Edit::Temple);
    assert_eq!(d.editor.as_ref().unwrap().charge, 0);
}

pub fn check_loop(d: &mut Day) {
    d.editor.as_mut().unwrap().selected = 5;
    d.edit(Edit::Place(4));
    d.edit(Edit::Catalogue(Some(0)));
}
#[test]
fn placement_limits_and_reindex() {
    let mut d = Day::default();
    d.phase = Phase::Management;
    d.add_rep(1100., false);
    d.edit(Edit::Open);
    check_loop(&mut d);
    d.edit(Edit::Place(6));
    assert_eq!(d.editor.as_ref().unwrap().plan.features.len(), 1);
    d.edit(Edit::Material);
    d.edit(Edit::Place(14));
    assert_eq!(d.editor.as_ref().unwrap().plan.features.len(), 1);
    d.edit(Edit::Place(6));
    d.edit(Edit::Place(0));
    d.edit(Edit::Material);
    let e = d.editor.as_mut().unwrap();
    assert!(e.plan.steel);
    assert_eq!(e.plan.features.len(), 2);
    e.selected = 4;
    d.edit(Edit::Insert);
    assert_eq!(d.editor.as_ref().unwrap().plan.features[1].seg, 6);
    d.edit(Edit::Remove);
    d.editor.as_mut().unwrap().selected = 5;
    d.edit(Edit::Remove);
    assert!(d.editor.unwrap().plan.features.is_empty());
}

#[test]
fn undo_and_switch_modes() {
    let mut d = Day::default();
    d.phase = Phase::Management;
    d.add_rep(1100., false);
    d.edit(Edit::Open);
    d.edit(Edit::Mode);
    let base = d.editor.as_ref().unwrap().plan.clone();
    d.edit(Edit::Append(0));
    assert_ne!(d.editor.as_ref().unwrap().plan, base);
    d.edit(Edit::Undo);
    d.edit(Edit::Mode);
    assert_eq!(d.editor.as_ref().unwrap().plan, base);
    d.edit(Edit::Mode);
    for _ in 0..22 {
        d.edit(Edit::Append(0));
    }
    assert_eq!(d.editor.as_ref().unwrap().parts.len(), 18);
    d.edit(Edit::Clear);
    assert!(d.editor.unwrap().parts.is_empty());
}

#[test]
fn dragging_and_reopening_reuses_marker_assets() {
    let mut world = World::new();
    let mut meshes = Assets::<Mesh>::default();
    let mut paints = Assets::<StandardMaterial>::default();
    let mut pool = MarkerPool::new(&mut meshes, &mut paints);
    let mut pts = Plan::preset(1).pts;
    pool.sync(&mut world.commands(), &pts, 0, Vec3::ZERO);
    world.flush();
    let original = pool.points.clone();
    for step in 0..1000 {
        let i = step % pts.len();
        pts[i][1] += 0.01;
        pool.sync(&mut world.commands(), &pts, i, Vec3::ZERO);
        world.flush();
        for (j, &(entity, _, _)) in pool.points.iter().enumerate() {
            assert_eq!(entity, original[j].0);
            assert_eq!(
                world.get::<Transform>(entity).unwrap().translation,
                Vec3::from(pts[j]) + Vec3::Y * 0.4
            );
            assert_eq!(
                world
                    .get::<MeshMaterial3d<StandardMaterial>>(entity)
                    .unwrap()
                    .0
                    .id(),
                pool.paints[usize::from(i == j)].0.id()
            );
        }
    }
    for _ in 0..100 {
        pool.sync(&mut world.commands(), &[], 0, Vec3::ZERO);
        world.flush();
        assert_eq!(world.query::<&Marker>().iter(&world).count(), 0);
        pool.sync(&mut world.commands(), &pts, 1, crate::temple::OFFSET);
        world.flush();
        assert_eq!(world.query::<&Marker>().iter(&world).count(), pts.len());
    }
    assert_eq!(meshes.len(), 1);
    assert_eq!(paints.len(), 2);
}
