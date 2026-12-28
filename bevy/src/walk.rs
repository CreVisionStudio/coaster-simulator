use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
#[derive(Resource)]
pub struct Walker {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}
impl Default for Walker {
    fn default() -> Self {
        Self {
            pos: Vec3::new(-8., 3.2, 5.6),
            yaw: -0.5,
            pitch: -0.08,
        }
    }
}
pub fn floor(x: f32, z: f32) -> f32 {
    let stair = |r: f32| (r.clamp(0., 1.) * 20.).ceil() * 0.16;
    if x.abs() <= 12. && (0.95..=9.2).contains(&z) || x.abs() <= 12.8 && (-4.6..=-0.95).contains(&z)
    {
        3.2
    } else if (-12.15..=-9.85).contains(&x) && (8.3..=15.3).contains(&z) {
        stair((15.3 - z) / 7.)
    } else if (6.5..=8.7).contains(&z) && (12.0..=19.3).contains(&x.abs()) {
        stair((19.3 - x.abs()) / 7.3)
    } else if (12.7..=19.9).contains(&x) && (-4.2..=-2.6).contains(&z) {
        stair((19.9 - x) / 7.2)
    } else {
        0.
    }
}
impl Walker {
    fn step(&mut self, dir: Vec3, dt: f32, temple: bool) {
        let local = |p: Vec3| {
            if temple && p.x > 28. {
                p - crate::temple::OFFSET
            } else {
                p
            }
        };
        for axis in [0, 2] {
            let mut p = self.pos;
            p[axis] += dir[axis] * dt;
            p.x = p.x.clamp(-25., if temple { 84. } else { 27. });
            p.z = p.z.clamp(if temple { -48. } else { -41. }, 27.);
            let world = p;
            let p = local(world);
            let shop = p.y < 2. && (-20.5..=-13.8).contains(&p.x) && (13.0..=18.6).contains(&p.z);
            let bed = p.y > 1. && p.x.abs() <= 13.2 && p.z.abs() <= 1.55;
            let machines = (p.y - 3.2).abs() < 1.5
                && (p.xz().distance(Vec2::new(8.6, 2.6)) < 0.85
                    || p.xz().distance(Vec2::new(10.95, 2.6)) < 0.75);
            if !shop && !bed && !machines && floor(p.x, p.z) - p.y <= 0.65 {
                self.pos = world;
            }
        }
        let p = local(self.pos);
        let h = floor(p.x, p.z);
        self.pos.y += (h - self.pos.y).clamp(-7. * dt, 4.5 * dt);
    }
    pub fn view(&self) -> Transform {
        Transform::from_translation(self.pos + Vec3::Y * 1.62)
            .with_rotation(Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch))
    }
}
pub fn walk(
    pad: Res<crate::touch::Pad>,
    day: Res<crate::day::Day>,
    ride: Res<crate::ride::Ride>,
    mut walker: ResMut<Walker>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut cursor: Single<&mut CursorOptions>,
    mut cam: Single<&mut Transform, With<Camera3d>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
    if day.office.complaint > 0.
        || day.selected.is_some()
        || matches!(
            day.phase,
            crate::day::Phase::Summary | crate::day::Phase::Management
        )
    {
        return;
    }
    if !pad.enabled && mouse.just_pressed(MouseButton::Left) {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
    if ride.front || ride.pedal {
        return;
    }
    if !cursor.visible && !pad.enabled {
        walker.yaw -= motion.delta.x * 0.0024;
        walker.pitch = (walker.pitch - motion.delta.y * 0.0024).clamp(-1.25, 1.25);
    }
    let held = |k| keys.pressed(k) as i32 as f32;
    let dir = Vec3::new(
        held(KeyCode::KeyD) - held(KeyCode::KeyA),
        0.,
        held(KeyCode::KeyS) - held(KeyCode::KeyW),
    )
    .normalize_or_zero();
    let speed = if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
        4.6
    } else {
        2.9
    };
    let v = Quat::from_rotation_y(walker.yaw)
        * if pad.stick != Vec2::ZERO {
            pad.velocity()
        } else {
            dir * speed
        };
    let n = (time.delta_secs() * 60.).ceil().max(1.);
    for _ in 0..n as usize {
        walker.step(v, time.delta_secs() / n, day.office.temple.is_some());
    }
    **cam = walker.view();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stairs_connect() {
        assert_eq!(floor(-11., 9.), 3.2);
        assert_eq!(floor(-11., 15.3), 0.);
        assert!((floor(15.65, 7.) - 1.6).abs() < 0.17);
    }
    #[test]
    fn bed_blocks_crossing() {
        let mut w = Walker::default();
        for _ in 0..150 {
            w.step(Vec3::NEG_Z * 4.6, 1. / 60., false)
        }
        assert!((1.55..1.64).contains(&w.pos.z));
    }
}
