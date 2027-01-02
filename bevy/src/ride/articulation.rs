//! Distance measured along the inside of bends for positioning trailing cars.
//! Running speed and lead-car position remain in rail-centre metres.
use super::{OFFSETS, Track};
use bevy::prelude::*;

pub(super) struct Spacing {
    cumulative: Vec<f32>,
    step: f32,
}

impl Spacing {
    pub(super) fn new(frames: &[(Vec3, Quat)], length: f32) -> Self {
        let n = frames.len();
        let step = length / n as f32;
        // Project curvature onto the coach axes. The seat backs sweep a
        // larger arc than the wheel assemblies. Roll alone needs no extra gap.
        let compression: Vec<_> = frames
            .iter()
            .enumerate()
            .map(|(i, &(_, q))| {
                let next = frames[(i + 1) % n].1;
                let bend = q.inverse() * (next * Vec3::NEG_Z) / step;
                // Envelope including a margin around the 1.52m seat backs,
                // undercarriage and 0.86m half-width at the corners.
                (bend.x.abs() * 1.08 + (1.55 * bend.y).max(-0.27 * bend.y)).min(0.55)
            })
            .collect();
        let mut cumulative = Vec::with_capacity(n + 1);
        cumulative.push(0.);
        let half = ((1.25 / step).round() as usize).min(n / 2);
        // Include the bend under both wheel trucks, even if the centre
        // of the coach has just entered the following straight.
        let envelope: Vec<_> = (0..n)
            .map(|i| {
                (0..=half)
                    .map(|j| compression[(i + n + j - half / 2) % n])
                    .fold(0.0_f32, f32::max)
            })
            .collect();
        let mut total = 0.0_f64;
        for i in 0..n {
            // Smooth over one coach length. Keep the platform straight at
            // its authored spacing for loading, gates and restraint checks.
            let s = step * i as f32;
            let average = (0..=2 * half)
                .map(|j| envelope[(i + n + j - half) % n])
                .sum::<f32>()
                / (2 * half + 1) as f32;
            let rate = if s < 7. || s > length - 7. {
                1.
            } else {
                (1. - average).max(0.59)
            };
            total += f64::from(step * rate);
            cumulative.push(total as f32);
        }
        Self { cumulative, step }
    }
    fn length(&self) -> f32 {
        *self.cumulative.last().unwrap()
    }
    fn coordinate(&self, s: f32) -> f32 {
        let x = s / self.step;
        let i = (x as usize).min(self.cumulative.len() - 2);
        self.cumulative[i].lerp(self.cumulative[i + 1], (x - i as f32).clamp(0., 1.))
    }
    fn rail_distance(&self, c: f32) -> f32 {
        let x = c.rem_euclid(self.length());
        let j = self
            .cumulative
            .partition_point(|&p| p <= x)
            .clamp(1, self.cumulative.len() - 1);
        let a = self.cumulative[j - 1];
        self.step * ((j - 1) as f32 + (x - a) / (self.cumulative[j] - a))
    }
}

impl Track {
    pub(crate) fn coach(&self, distance: f32, offset: f32, extra: bool) -> Transform {
        let lead = OFFSETS[usize::from(!extra)];
        if offset == lead || distance == 0. || distance == self.length {
            return self.pose(distance + offset);
        }
        let head = (distance + lead).rem_euclid(self.length);
        let target = self.spacing.coordinate(head) - (lead - offset);
        self.pose(self.spacing.rail_distance(target))
    }
    pub(crate) fn train_gap(&self, rear: f32, front: f32, extra: bool) -> f32 {
        let lead = OFFSETS[usize::from(!extra)];
        let at = |d: f32| self.spacing.coordinate((d + lead).rem_euclid(self.length));
        (at(front) - at(rear)).rem_euclid(self.spacing.length())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates_and_lead_car_stay_fixed_and_followers_move_forward() {
        for level in 1..=5 {
            let t = Track::load(level);
            for extra in [true, false] {
                let first = usize::from(!extra);
                for &off in &OFFSETS[first..6 - first] {
                    assert_eq!(t.coach(0., off, extra), t.pose(off));
                    for i in 0..2048 {
                        let step = t.length / 2048.;
                        let d = i as f32 * step;
                        let car = t.coach(d, off, extra);
                        if off == OFFSETS[first] {
                            assert_eq!(car, t.pose(d + off));
                        }
                        let delta = t.coach(d + step, off, extra).translation - car.translation;
                        assert!(delta.dot(*car.forward()) > 0. && delta.length() < 1.71 * step);
                    }
                }
            }
        }
    }

    #[test]
    fn seat_centres_clear_in_every_preset() {
        for level in 1..=5 {
            let t = Track::load(level);
            for k in 0..4096 {
                let d = t.length * k as f32 / 4096.;
                let seat = |i: usize| t.coach(d, OFFSETS[i], true).transform_point(Vec3::Y * 0.60);
                for i in 1..6 {
                    assert!(
                        seat(0).distance(seat(i)) > 2.39,
                        "preset {level}, offset {d}, car {i}"
                    );
                }
            }
        }
    }

    #[test]
    fn inside_bends_leave_room_at_known_contact_points() {
        for (level, s) in [
            (1, 71.98),
            (2, 96.2),
            (3, 111.6),
            (3, 111.8),
            (3, 112.464),
            (4, 97.4),
            (4, 98.039),
            (4, 115.58),
            (4, 119.),
            (4, 122.),
            (4, 136.9),
            (5, 78.5),
            (5, 113.02),
        ] {
            let t = Track::load(level);
            let d = s + 2.4 - OFFSETS[1];
            let center = |off| t.coach(d, off, false).transform_point(Vec3::Y * 0.60);
            let gap = center(OFFSETS[1]).distance(center(OFFSETS[2]));
            println!("preset {level} at {s}: {gap}");
            assert!(gap > 2.4, "preset {level} at {s}: {gap}");
        }
    }
}

#[derive(Component)]
pub(crate) struct Drawbar {
    train: usize,
    pair: usize,
    sleeve: bool,
}

pub(crate) fn setup_drawbars(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cylinder::new(1., 1.).mesh().resolution(16));
    let finishes = [
        (Color::srgb(0.38, 0.41, 0.43), 0.28),
        (Color::srgb(0.18, 0.16, 0.14), 0.46),
    ]
    .map(|(color, roughness)| {
        mats.add(StandardMaterial {
            base_color: color,
            metallic: 0.78,
            perceptual_roughness: roughness,
            ..default()
        })
    });
    for train in 0..3 {
        for pair in 0..5 {
            for sleeve in [false, true] {
                commands.spawn((
                    Drawbar {
                        train,
                        pair,
                        sleeve,
                    },
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(finishes[usize::from(sleeve)].clone()),
                    Visibility::Hidden,
                ));
            }
        }
    }
}

pub(crate) fn drawbars(
    track: Res<Track>,
    day: Res<crate::day::Day>,
    ride: Res<super::Ride>,
    second: Res<crate::second::Second>,
    temple: Res<crate::temple::Temple>,
    mut bars: Query<(&Drawbar, &mut Transform, &mut Visibility)>,
) {
    let poses = |t: &Track, d: f32, extra: bool| OFFSETS.map(|off| t.coach(d, off, extra));
    let trains = [
        Some(poses(&track, ride.distance, day.office.extra)),
        day.office
            .second
            .then(|| poses(&track, second.distance, day.office.extra)),
        temple
            .track
            .as_ref()
            .map(|t| poses(t, temple.ride.distance, true)),
    ];
    for (bar, mut xf, mut visible) in &mut bars {
        *visible = Visibility::Hidden;
        let Some(cars) = &trains[bar.train] else {
            continue;
        };
        let first = usize::from(bar.train != 2 && !day.office.extra);
        if bar.pair < first
            || bar.pair >= 5 - first
            || (bar.train == 0 && ride.front && !ride.pedal && bar.pair == first)
        {
            continue;
        }
        let origin = if bar.train == 2 {
            crate::temple::OFFSET
        } else {
            Vec3::ZERO
        };
        // The exported socket sits 0.24m above the 0.16m carriage base.
        let a = cars[bar.pair].transform_point(Vec3::new(0., 0.40, 1.17));
        let b = cars[bar.pair + 1].transform_point(Vec3::new(0., 0.40, -0.98));
        let length = a.distance(b);
        if length < 0.01 {
            continue;
        }
        let (radius, end) = if bar.sleeve {
            (0.079, 0.5)
        } else {
            (0.052, 1.)
        };
        *xf = Transform::from_translation(origin + a.lerp(b, end * 0.5))
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, (b - a) / length))
            .with_scale(Vec3::new(radius, length * end, radius));
        *visible = Visibility::Inherited;
    }
}
