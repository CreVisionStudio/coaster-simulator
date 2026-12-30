use crate::locale::text as tr;
use crate::{
    day::Day,
    hud::Action,
    ride::Track,
    temple::{OFFSET, Temple},
    walk::Walker,
};
use bevy::{
    input::mouse::AccumulatedMouseScroll, prelude::*, render::render_resource::PrimitiveTopology,
};
use serde::{Deserialize, Serialize};
const W: usize = 53;
const N: usize = W * 36;
#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct Land(Vec<(f32, bool)>);
fn point(i: usize) -> Vec2 {
    Vec2::new((i % W) as f32 * 2. - 26., (i / W) as f32 * 2. - 42.)
}
pub fn near(t: &Track, p: Vec2, r: f32) -> bool {
    (0..(t.length / 1.5).ceil() as usize)
        .any(|i| t.pose(i as f32 * 1.5).translation.xz().distance_squared(p) < r * r)
}
fn protected(p: Vec2, t: &Track, b: Option<&Track>) -> bool {
    let path = |x: f32| {
        (x > -21. && x < 17. && p.y > -7. && p.y < 22.)
            || (x.abs() < 26. && (22.0..28.).contains(&p.y))
    };
    path(p.x)
        || near(t, p, 3.4)
        || b.is_some_and(|b| path(p.x - OFFSET.x) || near(b, p - OFFSET.xz(), 3.4))
}
impl Land {
    pub fn height(&self, p: Vec2) -> f32 {
        if self.0.is_empty() {
            return 0.;
        }
        let v = ((p - point(0)) / 2.).clamp(Vec2::ZERO, Vec2::new(52., 35.));
        let x = (v.x as usize).min(51);
        let z = (v.y as usize).min(34);
        let i = z * W + x;
        let row = |j: usize| self.0[j].0.lerp(self.0[j + 1].0, v.x - x as f32);
        row(i).lerp(row(i + W), v.y - z as f32)
    }
    pub fn valid(&self) -> bool {
        self.0.is_empty()
            || self.0.len() == N && self.0.iter().all(|(h, _)| (-1.6..=4.5).contains(h))
    }
    pub fn apply(&mut self, p: Vec2, tool: usize, r: f32, t: &Track, b: Option<&Track>) -> bool {
        let mut changed = false;
        self.0.resize(N, (0., false));
        for (i, (h, wet)) in self.0.iter_mut().enumerate() {
            let q = point(i);
            let dist = q.distance(p);
            if dist > r || protected(q, t, b) {
                continue;
            }
            let f = 0.5 + 0.5 * (std::f32::consts::PI * dist / r).cos();
            let old = *h;
            match tool {
                0 => *h += 0.45 * f,
                1 => {
                    *h -= 0.45 * f;
                    if *h > -0.2 {
                        *wet = false
                    }
                }
                2 => *h += 0.85 * f,
                3 => {
                    *h = h.min(-0.55);
                    *wet = true
                }
                _ => {
                    *h -= h.signum() * h.abs().min(0.6 * f);
                    *wet = false
                }
            }
            *h = h.clamp(-1.6, 4.5);
            changed |= (*h - old).abs() > 0.001 || tool == 3;
        }
        changed
    }
    fn mesh(&self, water: bool) -> Option<Mesh> {
        let mut v = vec![];
        let mut colors = vec![];
        for i in 0..N - W {
            if i % W == W - 1 || water && ![i, i + 1, i + W, i + W + 1].iter().any(|&j| self.0[j].1)
            {
                continue;
            }
            for j in [i, i + W, i + 1, i + 1, i + W, i + W + 1] {
                let p = point(j);
                let h = self.0[j].0;
                v.push([p.x, if water { 0.10 } else { h + 0.02 }, p.y]);
                let c = if water {
                    Vec3::new(0.16, 0.52, 0.65)
                } else if h < -0.15 {
                    Vec3::new(0.76, 0.68, 0.50).lerp(Vec3::new(0.48, 0.38, 0.27), -h / 1.6)
                } else {
                    Vec3::new(0.30, 0.52, 0.28)
                        .lerp(Vec3::new(0.55, 0.58, 0.34), (h / 3.5).clamp(0., 1.))
                };
                colors.push(Color::srgb(c.x, c.y, c.z).to_linear().to_f32_array());
            }
        }
        if v.is_empty() {
            return None;
        }
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, v)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        m.compute_flat_normals();
        Some(m)
    }
}
#[derive(Clone)]
pub struct Tools {
    pub tool: usize,
    pub radius: i32,
    pub focus: Vec3,
    pub height: f32,
    pub yaw: f32,
    blocked: bool,
}
impl Default for Tools {
    fn default() -> Self {
        Self {
            tool: 0,
            radius: 4,
            focus: Vec3::new(0., 0., -6.),
            height: 40.,
            yaw: 0.,
            blocked: false,
        }
    }
}
impl Tools {
    pub fn rows(&self, en: bool, rows: &mut Vec<(String, Option<Action>)>) {
        rows.push((
            local_fmt!(
                en,
                "地形編集　ブラシ {}m",
                "Terrain   Brush {}m",
                self.radius
            ),
            None,
        ));
        for (i, name) in [
            tr(en, "土を足す"),
            tr(en, "下げる"),
            tr(en, "丘"),
            tr(en, "水辺"),
            tr(en, "平らに"),
        ]
        .iter()
        .enumerate()
        {
            rows.push((
                name.to_string(),
                (self.tool != i).then_some(Action::Brush(i)),
            ))
        }
        for i in [-1, 1] {
            rows.push((
                local_fmt!(en, "ブラシ {i:+}m", "Brush {i:+}m"),
                Some(Action::Radius(i)),
            ))
        }
        rows.push((tr(en, "WASD 移動　Q/E 回転　Esc 終了").into(), None));
        if self.blocked {
            rows.push((tr(en, "ここは変更できません").into(), None))
        }
    }
}
#[derive(Component)]
pub struct Ground;
pub fn update(
    pad: Res<crate::touch::Pad>,
    mut d: ResMut<Day>,
    t: Res<Track>,
    site: Res<Temple>,
    mut camera: Single<(&Camera, &mut Transform), With<Camera3d>>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    walker: Res<Walker>,
    mut cmd: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    ground: Query<Entity, With<Ground>>,
    mut last: Local<(bool, Land)>,
) {
    use KeyCode::*;
    if d.office.page >= 10 && keys.just_pressed(Escape) {
        d.office.page = 0
    }
    if d.office.page >= 10 {
        if keys.just_pressed(KeyR) {
            d.office.palette.rotate();
        }
        d.office.palette.hover = None;
        let page = d.office.page;
        last.0 = true;
        let a = &mut d.office.tools;
        let axis = |p, n| keys.pressed(p) as i32 as f32 - keys.pressed(n) as i32 as f32;
        a.yaw += (keys.just_pressed(KeyE) as i32 - keys.just_pressed(KeyQ) as i32) as f32
            * std::f32::consts::FRAC_PI_8;
        let rot = Quat::from_rotation_y(a.yaw);
        let dir = Vec3::new(
            axis(KeyD, KeyA) + axis(ArrowRight, ArrowLeft),
            0.,
            axis(KeyS, KeyW) + axis(ArrowDown, ArrowUp),
        )
        .normalize_or_zero();
        a.focus = (a.focus + rot * dir * a.height * 0.55 * time.delta_secs())
            .clamp(Vec3::new(-24., 0., -46.), Vec3::new(80., 0., 24.));
        let pos = if pad.enabled {
            pad.aim
        } else {
            window
                .cursor_position()
                .filter(|p| p.x < window.width() - 430.)
        };
        if pos.is_some() {
            a.height = (a.height
                * if wheel.delta.y > 0. {
                    0.88
                } else if wheel.delta.y < 0. {
                    1.14
                } else {
                    1.
                })
            .clamp(14., 70.)
        }
        *camera.1 = Transform::from_translation(a.focus + rot * Vec3::new(0., 1., 0.62) * a.height)
            .looking_at(a.focus, Vec3::Y);
        if let Some(pos) = pos
            && let Ok(ray) = camera.0.viewport_to_world(
                &GlobalTransform::from(*camera.1),
                crate::render::window_to_viewport(camera.0, pos, window.size()),
            )
            && ray.direction.y < -0.02
        {
            let raw = ray.get_point(-ray.origin.y / ray.direction.y).xz();
            let (tool, r) = (a.tool, a.radius);
            let p = if page == 10 || d.office.palette.snap {
                (raw * 2.).round() / 2.
            } else {
                raw
            };
            let right = pad.remove || (!pad.enabled && mouse.just_pressed(MouseButton::Right));
            let left = pad.place || (!pad.enabled && mouse.just_pressed(MouseButton::Left));
            if page == 11 {
                d.preview_decor(p, &t, site.track.as_ref());
            }
            if right || page == 11 && left {
                d.decorate(p, right, &t, site.track.as_ref());
            } else if page == 10 && left {
                d.office.tools.blocked =
                    !d.office
                        .land
                        .apply(p, tool, r as f32, &t, site.track.as_ref());
            }
        }
    } else if last.0 {
        *camera.1 = walker.view();
        last.0 = false
    }
    let land = &d.office.land;
    if last.1 == *land {
        return;
    }
    last.1 = land.clone();
    for e in &ground {
        cmd.entity(e).despawn();
    }
    if !land.0.iter().any(|(h, w)| h.abs() > 0.01 || *w) {
        return;
    }
    for water in [false, true] {
        if let Some(mesh) = land.mesh(water) {
            cmd.spawn((
                Ground,
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(mats.add(StandardMaterial {
                    perceptual_roughness: if water { 0.22 } else { 0.95 },
                    ..default()
                })),
            ));
        }
    }
}
#[test]
fn brush_protection_limits_and_save() {
    let t = Track::default();
    let mut l = Land::default();
    assert!(!l.apply(Vec2::ZERO, 0, 4., &t, None));
    let p = Vec2::new(34., -32.);
    let i = 5 * W + 30;
    for _ in 0..8 {
        l.apply(p, 2, 4., &t, None);
    }
    assert_eq!(l.0[i].0, 4.5);
    l.apply(p, 3, 4., &t, None);
    assert_eq!(l.0[i], (-0.55, true));
    let copy: Land = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
    assert!(copy == l);
    l.apply(p, 4, 4., &t, None);
    assert_eq!(l.0[i], (0., false));
    for _ in 0..8 {
        l.apply(p, 1, 4., &t, None);
    }
    assert_eq!(l.0[i].0, -1.6);
}
