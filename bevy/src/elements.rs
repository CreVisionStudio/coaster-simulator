//! Geometry and roll profiles from main.gd's GIMMICK_DEFS and _gimmick_points.
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Placement {
    pub seg: usize,
    pub id: usize,
}
pub struct Def {
    pub key: &'static str,
    pub name: &'static str,
    pub level: i32,
    pub fee: i32,
    pub kind: &'static str,
    pub steel: bool,
    pub speed: f32,
}
pub const DEFS: &[Def] = &[
    Def {
        key: "airtime",
        name: "エアタイムヒル",
        level: 1,
        fee: 800,
        kind: "hill",
        steel: false,
        speed: 0.0,
    },
    Def {
        key: "helix",
        name: "ヘリックス",
        level: 1,
        fee: 1500,
        kind: "helix",
        steel: false,
        speed: 0.0,
    },
    Def {
        key: "overbank",
        name: "オーバーバンクドターン",
        level: 1,
        fee: 1200,
        kind: "overbank",
        steel: false,
        speed: 0.0,
    },
    Def {
        key: "tunnel",
        name: "トンネル",
        level: 1,
        fee: 2000,
        kind: "tunnel",
        steel: false,
        speed: 0.0,
    },
    Def {
        key: "loop",
        name: "バーティカルループ",
        level: 2,
        fee: 3000,
        kind: "loop",
        steel: false,
        speed: 0.0,
    },
    Def {
        key: "corkscrew",
        name: "コークスクリュー",
        level: 2,
        fee: 2500,
        kind: "corkscrew",
        steel: false,
        speed: 0.0,
    },
    Def {
        key: "zero_g",
        name: "ゼロGロール",
        level: 3,
        fee: 3500,
        kind: "roll",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "heartline",
        name: "ハートラインロール",
        level: 3,
        fee: 3000,
        kind: "roll",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "immelmann",
        name: "インメルマン",
        level: 4,
        fee: 4000,
        kind: "immelmann",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "dive_loop",
        name: "ダイブループ",
        level: 4,
        fee: 4000,
        kind: "dive_loop",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "cobra",
        name: "コブラロール",
        level: 5,
        fee: 8000,
        kind: "cobra",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "batwing",
        name: "バットウィング",
        level: 5,
        fee: 8000,
        kind: "cobra",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "stall",
        name: "ゼロGストール",
        level: 6,
        fee: 5000,
        kind: "stall",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "cutback",
        name: "カットバック",
        level: 6,
        fee: 3500,
        kind: "cutback",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "lsm",
        name: "LSMランチ",
        level: 7,
        fee: 12000,
        kind: "launch",
        steel: true,
        speed: 15.0,
    },
    Def {
        key: "multi_launch",
        name: "マルチランチ",
        level: 7,
        fee: 6000,
        kind: "launch",
        steel: true,
        speed: 14.0,
    },
    Def {
        key: "dive_drop",
        name: "ダイブドロップ",
        level: 8,
        fee: 6000,
        kind: "dive_drop",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "pretzel",
        name: "プレッツェルループ",
        level: 8,
        fee: 10000,
        kind: "pretzel",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "hydraulic",
        name: "ハイドロリックランチ",
        level: 9,
        fee: 15000,
        kind: "launch",
        steel: true,
        speed: 18.0,
    },
    Def {
        key: "spinning",
        name: "スピニングカー",
        level: 9,
        fee: 5000,
        kind: "spin",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "interlocking",
        name: "インタロックループ",
        level: 10,
        fee: 9000,
        kind: "interlocking",
        steel: true,
        speed: 0.0,
    },
    Def {
        key: "splashdown",
        name: "スプラッシュダウン",
        level: 10,
        fee: 3000,
        kind: "splash",
        steel: true,
        speed: 0.0,
    },
];
pub fn smooth(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}
pub struct Span {
    pub start: f32,
    pub end: f32,
    pub id: usize,
}
impl Span {
    pub fn roll(&self, s: f32) -> f32 {
        if s < self.start || s > self.end || self.start >= self.end {
            return 0.;
        }
        let u = (s - self.start) / (self.end - self.start);
        let hold = smooth(u.min(1. - u) / 0.38);
        match DEFS[self.id].kind {
            "pretzel" | "stall" => PI * hold,
            "cobra" | "roll" | "spin" => TAU * smooth(u),
            "immelmann" | "dive_loop" => {
                // Ease back to the transported frame before leaving the span.
                let start = if DEFS[self.id].kind == "immelmann" {
                    0.30
                } else {
                    0.
                };
                let phase = (u - start) / 0.70;
                PI * smooth(2. * phase.min(1. - phase))
            }
            "cutback" => PI * (PI * u).sin(),
            "overbank" => 0.34 * TAU * (PI * u).sin(),
            "helix" => 0.16 * TAU * (PI * u).sin(),
            _ => 0.,
        }
    }
}
impl Def {
    pub fn inversion(&self) -> bool {
        matches!(
            self.kind,
            "loop"
                | "corkscrew"
                | "pretzel"
                | "interlocking"
                | "cobra"
                | "immelmann"
                | "dive_loop"
                | "roll"
                | "stall"
                | "spin"
        )
    }
    fn insert(&self, a: Vec3, b: Vec3, out: &mut Vec<Vec3>) {
        let f = (b - a).with_y(0.).try_normalize().unwrap_or(Vec3::X);
        let y = Vec3::Y;
        let side = f.cross(y);
        match self.kind {
            "loop" | "pretzel" | "interlocking" | "cobra" => {
                let count = if matches!(self.kind, "interlocking" | "cobra") {
                    2
                } else {
                    1
                };
                // Keep the displaced lanes in sync with _gimmick_points.
                let radius = 3.2;
                let width = if count == 2 { 2.7 } else { radius };
                for i in 0..count {
                    let fraction = match (count, i) {
                        (1, _) => 0.18,
                        (_, 0) => 0.06,
                        _ => 0.76,
                    };
                    let mut start = a.lerp(b, fraction).with_y(a.y);
                    if i == 1 {
                        start += side * 4.;
                        out.push(start);
                    }
                    for j in 1..=32 {
                        let u = j as f32 / 32.;
                        let t = TAU * u;
                        let shift = if i == 0 {
                            side * 4. * smooth(u)
                        } else {
                            -side * 8. * smooth(u / 0.83) + y * (b.y - a.y) * smooth(u)
                        };
                        out.push(
                            start + f * (width * t.sin()) + y * (radius * (1. - t.cos())) + shift,
                        );
                    }
                }
            }
            "immelmann" | "dive_loop" => {
                for j in 1..=14 {
                    let t = PI * j as f32 / 14.;
                    out.push(a + f + 2.7 * (f * t.sin() + y * (1. - t.cos())))
                }
                // Match the baked track: continue along -f at the crest,
                // then turn through a semicircle before the descent.
                let crest = *out.last().unwrap();
                for j in 1..=14 {
                    let t = PI * j as f32 / 14.;
                    out.push(crest + 2.35 * (side * (1. - t.cos()) - f * t.sin()));
                }
                let exit = *out.last().unwrap();
                let handle = f * (exit.distance(b) / 3.);
                for j in 1..12 {
                    let t = j as f32 / 12.;
                    let u = 1. - t;
                    out.push(
                        u * u * u * exit
                            + 3. * u * u * t * (exit + handle)
                            + 3. * u * t * t * (b - handle)
                            + t * t * t * b,
                    );
                }
            }
            kind => {
                let n = match kind {
                    "corkscrew" => 24,
                    "helix" => 20,
                    "hill" | "splash" => 10,
                    "dive_drop" => 14,
                    "launch" | "tunnel" => 6,
                    _ => 12,
                };
                for i in 1..n {
                    let t = i as f32 / n as f32;
                    let mut p = a.lerp(b, t);
                    let h = (PI * t).sin();
                    match kind {
                        "corkscrew" => {
                            p.y = a.y.lerp(b.y, smooth(t));
                            p += (side * (TAU * t).sin() * smooth((1. - t) / 0.48)
                                + y * (1. - (TAU * t).cos()))
                                * 1.35
                                * smooth(t * 4.)
                                * smooth((1. - t) * 4.)
                        }
                        "roll" | "spin" => p.y = a.y.lerp(b.y, smooth(t)) + 1.5 * h * h,
                        "stall" => p.y += 1.8 * h,
                        "cutback" => p.y += 1.4 * h,
                        "overbank" => p += side * h * 1.6,
                        "helix" => p += side * (TAU * t).sin() * 2.3 + y * h * 1.2,
                        "hill" => p.y += 2.1 * h,
                        "dive_drop" => {
                            let low = (b.y - 1.).max(1.2);
                            p.y = if t < 0.42 {
                                a.y + 2.6 * t / 0.42
                            } else if t < 0.72 {
                                a.y + 2.6 + (low - a.y - 2.6) * (t - 0.42) / 0.3
                            } else {
                                low + (b.y - low) * (t - 0.72) / 0.28
                            };
                        }
                        "splash" => p.y += (0.62 - p.y) * h,
                        _ => {}
                    }
                    out.push(p)
                }
            }
        }
    }
}
pub fn expand(
    plan: &crate::course::Plan,
    points: &mut Vec<Vec3>,
) -> (Vec<usize>, Vec<(usize, usize, usize)>) {
    let mut indices = vec![];
    let mut spans = vec![];
    for (seg, &p) in plan.pts.iter().enumerate() {
        let a = Vec3::from(p);
        let b = plan
            .pts
            .get(seg + 1)
            .copied()
            .map(Vec3::from)
            .unwrap_or(points[0]);
        indices.push(points.len());
        points.push(a);
        let items: Vec<_> = plan.features.iter().filter(|x| x.seg == seg).collect();
        for (i, x) in items.iter().enumerate() {
            let start = a.lerp(b, i as f32 / items.len() as f32);
            if i > 0 {
                points.push(start)
            }
            let first = points.len() - 1;
            DEFS[x.id].insert(
                start,
                a.lerp(b, (i + 1) as f32 / items.len() as f32),
                points,
            );
            spans.push((first, points.len(), x.id));
        }
    }
    (indices, spans)
}

#[test]
fn elements_affect_geometry_price_and_speed() {
    let mut p = crate::course::Plan::preset(1);
    p.steel = true;
    let mut t = crate::ride::Track::default();
    for (id, def) in DEFS.iter().enumerate() {
        p.features = vec![Placement { seg: 5, id }];
        let plan = p.bake();
        assert!(p.valid());
        assert_eq!(plan.spans.len(), 1);
        let s = plan.spans[0].start;
        assert!(plan.spans[0].end > s);
        assert!(
            plan.frames
                .iter()
                .all(|(p, q)| p.is_finite() && q.is_normalized()),
            "{}",
            def.key
        );
        t.install(plan);
        if def.kind == "launch" {
            assert_eq!(t.speed_target(s, 3.), def.speed)
        }
        if def.inversion() {
            assert_eq!(t.speed_target(s, 3.), 6.8)
        }
        if def.kind == "splash" {
            assert_eq!(t.speed_target(s, 17.), 6.)
        }
        if def.kind == "loop" {
            assert!((0..2048).any(|i| t.pose(t.length * i as f32 / 2048.).up().y < -0.9))
        }
    }
}

#[test]
fn half_rolls_recover_without_a_snap() {
    for (id, def) in DEFS.iter().enumerate() {
        if !matches!(def.kind, "immelmann" | "dive_loop") {
            continue;
        }
        let span = Span {
            start: 0.,
            end: 1.,
            id,
        };
        let angles = (0..=100)
            .map(|i| span.roll(i as f32 / 100.))
            .collect::<Vec<_>>();
        assert_eq!(angles[0], 0.);
        assert!(angles[100].abs() < 1e-5);
        assert!(angles.iter().any(|a| (a - PI).abs() < 1e-5));
        assert!(angles.windows(2).all(|w| (w[0] - w[1]).abs() < 0.14));
    }
}
