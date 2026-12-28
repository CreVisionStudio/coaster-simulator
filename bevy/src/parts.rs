//! The part builder steers back toward the plot before adding the station return.
use crate::{
    course::Plan,
    elements::{DEFS, Placement},
};
use bevy::prelude::*;
pub const NAMES: [&str; 14] = [
    "直線",
    "左カーブ",
    "右カーブ",
    "上り坂",
    "下り坂",
    "丘",
    "ドロップ",
    "バンクカーブ",
    "ループ",
    "コークスクリュー",
    "ゼロGロール",
    "ヘリックス",
    "トンネル",
    "LSMランチ",
];
pub const START: [usize; 7] = [3, 3, 1, 6, 5, 1, 0];
pub fn feature(id: usize) -> Option<usize> {
    let key = match id {
        5 => "airtime",
        7 => "overbank",
        8 => "loop",
        9 => "corkscrew",
        10 => "zero_g",
        11 => "helix",
        12 => "tunnel",
        13 => "lsm",
        _ => return None,
    };
    DEFS.iter().position(|d| d.key == key)
}
pub fn compose(parts: &[usize], steel: bool) -> Plan {
    let mut pos = Vec3::new(24., 3.3, -1.2);
    let mut dir = Vec2::new(0.25, -0.97).normalize();
    let mut pts = vec![pos.to_array()];
    let mut features = vec![];
    let horizontal = |v: Vec2| Vec3::new(v.x, 0., v.y);
    for &id in parts {
        let predicted = pos.xz() + dir * 10.;
        if !matches!(id, 1 | 2 | 7)
            && (predicted.x.abs() > 23.5 || !(-30.0..=-4.5).contains(&predicted.y))
        {
            dir = dir
                .lerp((Vec2::new(0., -14.) - pos.xz()).normalize_or_zero(), 0.75)
                .normalize_or_zero();
        }
        if let Some(key) = feature(id) {
            features.push(Placement {
                id: key,
                seg: pts.len() - 1,
            })
        }
        let forward = horizontal(dir);
        match id {
            1 | 2 | 7 => {
                let bank = id == 7;
                let angle = match id {
                    1 => -44_f32,
                    2 => 44.,
                    _ => -40.,
                }
                .to_radians();
                let mid = Vec2::from_angle(angle * 0.5).rotate(dir);
                let p = pos + horizontal(mid) * if bank { 5. } else { 5.2 };
                pts.push((p + Vec3::Y * if bank { 0.7 } else { 0. }).to_array());
                dir = Vec2::from_angle(angle).rotate(dir);
                pos = p + horizontal(dir) * if bank { 5. } else { 6. };
            }
            5 => {
                let mid = pos + forward * 3.5;
                pts.push(mid.with_y((mid.y + 2.2).min(20.)).to_array());
                pos += forward * 7.;
            }
            0 | 3 | 4 | 6 => {
                pos += forward * 6.;
                pos.y = match id {
                    3 => (pos.y + 3.).min(20.),
                    4 => (pos.y - 3.).max(3.4),
                    6 => (pos.y - 4.5).max(3.4),
                    _ => pos.y,
                }
            }
            _ => pos += forward * 9.,
        }
        pos = pos.clamp(Vec3::new(-24., 3.2, -31.), Vec3::new(24., 20., -2.8));
        pts.push(pos.to_array());
    }
    if pos.z > -6. {
        pos.x = pos.x.clamp(-20., 20.);
        pos.z = -6.5;
        pts.push(pos.to_array());
    }
    for i in 1..=3 {
        pts.push(
            pos.lerp(Vec3::new(-25., 3.32, -7.), i as f32 / 3.)
                .to_array(),
        )
    }
    pts.push([-21.5, 3.3, 0.]);
    Plan {
        pts,
        steel,
        features,
    }
}
pub fn preset(kind: usize, steel: bool) -> Plan {
    let mut plan = Plan::preset(3);
    plan.steel = steel;
    let changes: &[(usize, f32)] = match kind {
        0 => &[(3, 11.), (6, 6.5), (7, 3.2), (8, 7.5)],
        1 => &[(4, 11.), (5, 3.), (6, -3.), (9, -15.)],
        _ => &[(3, 14.5), (4, 12.), (5, 1.6), (6, 2.4)],
    };
    for &(i, value) in changes {
        plan.pts[i][usize::from(kind != 1)] = value;
    }
    plan
}
#[test]
fn all_parts_generate_finite_tracks() {
    for id in 0..NAMES.len() {
        let p = compose(&[3, 3, 1, id, 0], true);
        assert!(p.valid(), "{}", NAMES[id]);
        assert!(
            p.bake()
                .frames
                .iter()
                .all(|(v, q)| v.is_finite() && q.is_normalized())
        );
        assert_eq!(p.features.len(), usize::from(feature(id).is_some()));
    }
    assert!(compose(&START, false).valid());
    for k in 0..3 {
        assert!(preset(k, true).valid());
    }
}
