use bevy::prelude::*;
const QUEUE_PATH: &[Vec3] = &[
    Vec3::new(12.8, 0.0, 18.1),
    Vec3::new(8.8, 0.0, 18.1),
    Vec3::new(8.8, 0.0, 11.6),
    Vec3::new(5.9, 0.0, 11.6),
    Vec3::new(5.9, 0.0, 16.9),
    Vec3::new(3.0, 0.0, 16.9),
    Vec3::new(3.0, 0.0, 11.6),
    Vec3::new(0.1, 0.0, 11.6),
    Vec3::new(0.1, 0.0, 16.9),
    Vec3::new(-2.8, 0.0, 16.9),
    Vec3::new(-2.8, 0.0, 11.6),
    Vec3::new(-5.7, 0.0, 11.6),
    Vec3::new(-5.7, 0.0, 16.9),
    Vec3::new(-9.6, 0.0, 16.9),
    Vec3::new(-11.0, 0.0, 15.3),
    Vec3::new(-11.0, 1.6, 11.6),
    Vec3::new(-11.0, 3.2, 8.3),
    Vec3::new(-9.4, 3.2, 6.9),
];
const FASTPASS_PATH: &[Vec3] = &[
    Vec3::new(12.6, 0.0, 21.8),
    Vec3::new(12.6, 0.0, 19.45),
    Vec3::new(-9.6, 0.0, 19.45),
    Vec3::new(-9.6, 0.0, 16.9),
    Vec3::new(-11.0, 0.0, 15.3),
    Vec3::new(-11.0, 1.6, 11.6),
    Vec3::new(-11.0, 3.2, 8.3),
    Vec3::new(-9.4, 3.2, 6.9),
];

#[derive(Default)]
pub struct Lane {
    fast: bool,
    distance: f32,
    target: f32,
    offset: f32,
    side: f32,
}

impl Lane {
    pub fn moving(&self) -> bool {
        self.distance < self.target
    }
    fn path(&self) -> &'static [Vec3] {
        if self.fast { FASTPASS_PATH } else { QUEUE_PATH }
    }
    pub fn set(
        &mut self,
        fast: bool,
        row: usize,
        side: f32,
        priority_waiting: bool,
        initial: bool,
    ) {
        self.fast = fast;
        self.side = side;
        let total: f32 = self.path().windows(2).map(|p| p[0].distance(p[1])).sum();
        let spacing = row as f32 * 1.05;
        let mut goal = total - 3. - spacing;
        if !fast && priority_waiting && self.distance < 55.4 && goal > 55.4 {
            goal = 55.4 - spacing
        }
        self.target = goal.max(self.distance);
        if initial {
            self.distance = self.target;
            self.offset = side
        }
    }
    pub fn advance(&mut self, dt: f32) -> (Vec3, f32) {
        self.distance = (self.distance + dt * if self.fast { 2.6 } else { 1.45 }).min(self.target);
        self.offset += (self.side - self.offset).clamp(-0.9 * dt, 0.9 * dt);
        let mut d = self.distance;
        for p in self.path().windows(2) {
            let delta = p[1] - p[0];
            let len = delta.length();
            if d <= len {
                let normal = Vec3::new(-delta.z, 0., delta.x).normalize();
                return (
                    p[0] + delta * (d / len) + normal * self.offset,
                    delta.x.atan2(delta.z),
                );
            }
            d -= len;
        }
        unreachable!("queue stops before the platform")
    }
    pub fn approach(&self, route: &mut Vec<Vec3>) {
        let mut arc = 0.;
        let start = route.len();
        for p in self.path().windows(2) {
            arc += p[0].distance(p[1]);
            if arc > self.distance + 0.15 {
                route.push(p[1]);
            }
        }
        route[start..].reverse();
    }
}

#[test]
fn priority_holds_normal_lane_until_merge() {
    let mut lane = Lane::default();
    lane.set(false, 0, 0., true, false);
    lane.advance(1.);
    assert!(lane.moving());
    assert_eq!(lane.distance, 1.45);
    lane.advance(50.);
    assert_eq!(lane.distance, 55.4);
    assert!(!lane.moving());
    lane.set(false, 0, 0., false, false);
    lane.advance(10.);
    assert!(lane.distance > 55.4);
    lane.set(false, 10, 0., true, false);
    assert_eq!(lane.target, lane.distance);
}
#[test]
fn approaches_follow_both_lanes() {
    for fast in [true, false] {
        let mut lane = Lane::default();
        lane.set(fast, 0, 0., false, false);
        let mut path = vec![];
        lane.approach(&mut path);
        for p in &lane.path()[1..] {
            assert_eq!(path.pop(), Some(*p))
        }
        assert_eq!(lane.advance(100.).0.y > 1.6, true);
    }
}
