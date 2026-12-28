//! Station-anchored cubic Bézier paths sampled by arc length.
use bevy::{mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology};
use serde::{Deserialize, Serialize};
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Plan {
    pub pts: Vec<[f32; 3]>,
    pub steel: bool,
}
pub struct Path {
    pub length: f32,
    pub top: f32,
    pub start: f32,
    pub end: f32,
    pub frames: Vec<(Vec3, Quat)>,
}
impl Plan {
    pub fn preset(l: usize) -> Self {
        let h = [0., 7.3, 8.9, 11.5, 14.7, 17.9][l];
        let w = [0., 0., 0.8, 1.8, 2.8, 3.8][l];
        let mut pts = vec![
            [19.5, 1., 0.],
            [24., 1., -1.2],
            [25.8 + w * 0.3, 1. + (h - 1.) * 0.38, -7.5 - w * 0.3],
            [24. + w * 0.45, h, -15. - w * 0.4],
            [17.5 + w * 0.4, h - 0.2, -21. - w * 0.5],
            [10.5, 1. + (h - 1.) * 0.25, -22. - w * 0.5],
            [5.2, 1.7 + w * 0.25, -20.5 - w * 0.5],
            [0., 1. + (h - 1.) * 0.5, -19. - w * 0.4],
            [-5.2, 1.8 + w * 0.2, -20. - w * 0.5],
            [-10.5 - w * 0.4, 1.6, -17.5 - w * 0.3],
            [-17.5 - w * 0.5, 1.3, -12.5],
            [-25., 1.02, -7.],
            [-21.5, 1., 0.],
        ];
        if l >= 3 {
            pts[7][1] += 1.6
        }
        if l >= 4 {
            pts[5][1] += 1.8;
            pts[9][1] += 1.4
        }
        if l >= 5 {
            pts[6][1] += 2.2;
            pts[8][1] += 2.;
            pts[4][1] += 1.2
        }
        for p in &mut pts[4..11] {
            p[0] *= [0., 0.84, 0.96, 1.10, 1.24, 1.40][l];
            p[2] *= [0., 0.88, 0.97, 1.08, 1.18, 1.30][l]
        }
        for p in &mut pts {
            p[1] += 2.3
        }
        Self { pts, steel: l >= 3 }
    }
    pub fn valid(&self) -> bool {
        (8..=24).contains(&self.pts.len())
            && self.pts.iter().all(|&[x, y, z]| {
                x.abs() <= 32.
                    && (-40.0..=0.).contains(&z)
                    && (3.19..=if self.steel { 22. } else { 14. }).contains(&y)
            })
            && self
                .pts
                .windows(2)
                .all(|p| Vec3::from(p[0]).distance(Vec3::from(p[1])) > 0.05)
    }
    pub fn bake(&self) -> Path {
        let mut points: Vec<_> = [-13., -9., -4.5, 0., 4.5, 9., 13.]
            .map(|x| Vec3::new(x, 3.3, 0.))
            .to_vec();
        points.extend(self.pts.iter().copied().map(Vec3::from));
        let n = points.len();
        let tangent = |i: usize| {
            if i <= 7 || i == n - 1 {
                return Vec3::X;
            }
            let mut t = points[(i + 1) % n] - points[(i + n - 1) % n];
            if i == 8 || i == n - 2 {
                t.y = 0.
            }
            t.try_normalize().unwrap_or(Vec3::X)
        };
        let mut path = Path {
            length: 0.,
            start: 0.,
            end: 0.,
            top: self.pts.iter().map(|p| p[1]).fold(0., f32::max),
            frames: vec![],
        };
        let mut samples = vec![(0., points[3])];
        for k in 3..n + 3 {
            let i = k % n;
            let j = (i + 1) % n;
            if i == 8 {
                path.start = path.length
            }
            if i == 10 {
                path.end = path.length
            }
            let a = points[i];
            let d = points[j];
            let handle = if i == 6 || j == 0 {
                1.15
            } else {
                a.distance(d) * 0.36
            };
            let b = a + tangent(i) * handle;
            let c = d - tangent(j) * handle;
            for step in 1..=96 {
                let u = step as f32 / 96.;
                let p = a
                    .lerp(b, u)
                    .lerp(b.lerp(c, u), u)
                    .lerp(b.lerp(c, u).lerp(c.lerp(d, u), u), u);
                let dist = p.distance(samples.last().unwrap().1);
                if dist > 1e-5 {
                    path.length += dist;
                    samples.push((path.length, p))
                }
            }
        }
        let at = |s: f32| {
            let s = s.rem_euclid(path.length);
            let i = samples
                .partition_point(|(a, _)| *a <= s)
                .clamp(1, samples.len() - 1);
            let (a, p) = samples[i - 1];
            let (b, q) = samples[i];
            p.lerp(q, (s - a) / (b - a))
        };
        path.frames = (0..2048)
            .map(|i| {
                let s = i as f32 * path.length / 2048.;
                (
                    at(s),
                    Transform::IDENTITY
                        .looking_to(at(s + 0.35) - at(s - 0.35), Vec3::Y)
                        .rotation,
                )
            })
            .collect();
        path
    }
}
impl Path {
    pub fn cost(&self, steel: bool) -> i32 {
        ((500. + self.length * 10. + self.top * 80.) * if steel { 1.6 } else { 1. }).round() as i32
            * 17
    }
}

// Batch rails, cross ties and supports in one mesh per course.
#[derive(Default)]
struct Beams {
    pos: Vec<[f32; 3]>,
    norm: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    idx: Vec<u32>,
}
impl Beams {
    fn beam(&mut self, a: Vec3, b: Vec3, r: f32, color: [f32; 4]) {
        if a.distance_squared(b) < 1e-6 {
            return;
        }
        let rot = Transform::IDENTITY.looking_to(b - a, Vec3::Y).rotation;
        let x = rot * Vec3::X * r;
        let y = rot * Vec3::Y * r;
        let corners = [x + y, y - x, -x - y, x - y];
        for i in 0..4 {
            let p = corners[i];
            let q = corners[(i + 1) % 4];
            let base = self.pos.len() as u32;
            for pt in [a + p, b + p, b + q, a + q] {
                self.pos.push(pt.to_array());
                self.norm.push((p + q).normalize().to_array());
                self.colors.push(color);
            }
            self.idx
                .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}
pub fn mesh(track: &crate::ride::Track, steel: bool) -> Mesh {
    let mut m = Beams::default();
    let tie = if steel {
        [0.07, 0.22, 0.29, 1.]
    } else {
        [0.32, 0.135, 0.048, 1.]
    };
    for i in 0..512 {
        let a = track.pose(track.length * i as f32 / 512.);
        let b = track.pose(track.length * (i + 1) as f32 / 512.);
        for x in [-0.53, 0.53] {
            let p = Vec3::new(x, 0.105, 0.);
            m.beam(
                a.transform_point(p),
                b.transform_point(p),
                0.061,
                [0.56, 0.55, 0.49, 1.],
            );
        }
        if i % 3 == 0 {
            m.beam(
                a.translation - a.right() * 0.78,
                a.translation + a.right() * 0.78,
                0.08,
                tie,
            )
        }
        if i % 12 == 0 && (a.translation.z.abs() > 1. || a.translation.x.abs() > 13.) {
            for x in [-0.5, 0.5] {
                let p = a.translation + a.right() * x;
                m.beam(p, p.with_y(0.), 0.11, tie)
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, m.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, m.norm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, m.colors)
        .with_inserted_indices(Indices::U32(m.idx))
}
