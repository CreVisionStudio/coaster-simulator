//! Station-anchored cubic Bézier paths sampled by arc length.
use bevy::{mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology};
use serde::{Deserialize, Serialize};
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Plan {
    #[serde(default)]
    pub features: Vec<crate::elements::Placement>,
    pub pts: Vec<[f32; 3]>,
    pub steel: bool,
}
pub struct Path {
    pub spans: Vec<crate::elements::Span>,
    fees: i32,
    price_height: f32,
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
        if l == 3 {
            pts[8][1] += 2.;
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
        Self {
            features: vec![],
            pts,
            steel: l >= 3,
        }
    }
    pub fn valid(&self) -> bool {
        (8..=24).contains(&self.pts.len())
            && self.features.len() <= 8
            && self.features.iter().all(|x| {
                x.seg > 0
                    && x.seg < self.pts.len()
                    && crate::elements::DEFS
                        .get(x.id)
                        .is_some_and(|def| !def.steel || self.steel)
                    && self.features.iter().filter(|f| f.seg == x.seg).count() <= 2
            })
            && self.pts.iter().all(|&[x, y, z]| {
                x.abs() <= 32.
                    && (-40.0..=0.).contains(&z)
                    && (1.59..=if self.steel { 22. } else { 14. }).contains(&y)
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
        let (base, ranges) = crate::elements::expand(self, &mut points);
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
        let mut offsets = vec![0.; n];
        let mut path = Path {
            spans: vec![],
            fees: self
                .features
                .iter()
                .map(|x| crate::elements::DEFS[x.id].fee)
                .sum(),
            price_height: points.iter().map(|p| p.y).fold(0., f32::max),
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
            offsets[i] = path.length;
            if i == base[1] {
                path.start = path.length
            }
            if i == base[3] {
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
        for (a, b, id) in ranges {
            path.spans.push(crate::elements::Span {
                start: offsets[a],
                end: offsets[b % n],
                id,
            });
        }
        // Parallel transport retains a continuous up vector through vertical loops.
        let mut side = Vec3::Z;
        let mut axes = Vec::with_capacity(2048);
        for i in 0..2048 {
            let d = i as f32 * path.length / 2048.;
            let t = (at(d + 0.35) - at(d - 0.35))
                .try_normalize()
                .unwrap_or(Vec3::X);
            side = (side - t * t.dot(side))
                .try_normalize()
                .unwrap_or_else(|| t.any_orthonormal_vector());
            axes.push((d, t, side));
        }
        // Level each exit in the transported frame, then carry that change
        // through the rest of the circuit so there is no jump at the seam.
        for span in &path.spans {
            if span.end <= span.start
                || !matches!(
                    crate::elements::DEFS[span.id].kind,
                    "loop" | "pretzel" | "interlocking" | "cobra" | "corkscrew"
                )
            {
                continue;
            }
            let index = (span.end / path.length * axes.len() as f32).round() as usize;
            let (_, tangent, axis) = axes[index.min(axes.len() - 1)];
            let level = tangent.cross(Vec3::Y);
            if level.length_squared() < 0.01 {
                continue;
            }
            let correction = axis.cross(level).dot(tangent).atan2(axis.dot(level));
            for (d, t, sd) in &mut axes {
                if *d > span.start {
                    let weight =
                        crate::elements::smooth((*d - span.start) / (span.end - span.start));
                    *sd = Quat::from_axis_angle(*t, correction * weight) * *sd;
                }
            }
        }
        let side = axes.last().unwrap().2;
        let twist = side.y.atan2(side.z);
        // Finish correcting the transported bank on the last half-loop's
        // descent, before the straight back to the station.
        let (start, end) = path
            .spans
            .iter()
            .filter(|s| crate::elements::DEFS[s.id].inversion())
            .max_by(|a, b| a.end.total_cmp(&b.end))
            .filter(|s| {
                s.end > s.start
                    && matches!(crate::elements::DEFS[s.id].kind, "immelmann" | "dive_loop")
            })
            .map(|s| (s.start + 0.48 * (s.end - s.start), s.end))
            .unwrap_or((0.82 * path.length, path.length));
        for (d, t, sd) in axes {
            let roll = path.spans.iter().map(|span| span.roll(d)).sum::<f32>()
                + twist * crate::elements::smooth((d - start) / (end - start));
            let axis = Quat::from_axis_angle(t, roll) * sd;
            let rotation = Quat::from_mat3(&Mat3::from_cols(axis, axis.cross(t), -t)).normalize();
            path.frames.push((at(d), rotation))
        }
        path
    }
}
impl Path {
    pub fn cost(&self, steel: bool) -> i32 {
        ((500. + self.length * 10. + self.price_height * 80. + self.fees as f32)
            * if steel { 1.6 } else { 1. })
        .round() as i32
            * 17
    }
}

// Batch cross ties and supports in one mesh per course.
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
pub fn mesh(track: &crate::ride::Track, steel: bool, theme: usize) -> Mesh {
    let mut m = Beams::default();
    let paint = |i: usize| {
        let [r, g, b] = crate::decor::PAINT[i];
        Color::srgb(r, g, b).to_linear().to_f32_array()
    };
    let tie = if steel {
        [0.07, 0.22, 0.29, 1.]
    } else {
        [0.32, 0.135, 0.048, 1.]
    };
    for i in 0..512 {
        let a = track.pose(track.length * i as f32 / 512.);
        let b = track.pose(track.length * (i + 1) as f32 / 512.);
        for span in &track.spans {
            let d = track.length * i as f32 / 512.;
            if d < span.start || d > span.end {
                continue;
            }
            match crate::elements::DEFS[span.id].kind {
                "tunnel" => {
                    for x in [-1.35, 1.35] {
                        let p = Vec3::new(x, 2.7, 0.);
                        m.beam(a.transform_point(p), b.transform_point(p), 0.12, tie);
                        if i % 4 == 0 {
                            m.beam(
                                a.transform_point(Vec3::X * x),
                                a.transform_point(p),
                                0.12,
                                tie,
                            )
                        }
                    }
                    m.beam(
                        a.transform_point(Vec3::new(-1.5, 2.8, 0.)),
                        a.transform_point(Vec3::new(1.5, 2.8, 0.)),
                        0.21,
                        tie,
                    );
                }
                "launch" => m.beam(a.translation, b.translation, 0.14, [0.12, 0.26, 0.31, 1.]),
                "splash" => m.beam(
                    a.translation.with_y(-0.7),
                    b.translation.with_y(-0.7),
                    1.15,
                    [0.03, 0.41, 0.66, 1.],
                ),
                _ => {}
            }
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
                m.beam(
                    p,
                    p.with_y(0.),
                    0.11,
                    if theme == 0 {
                        tie
                    } else {
                        paint([0, 9, 9, 10, 10, 8, 9][theme])
                    },
                )
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, m.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, m.norm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, m.colors)
        .with_inserted_indices(Indices::U32(m.idx))
}
