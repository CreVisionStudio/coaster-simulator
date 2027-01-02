//! Frame input and presentation surround one renderer-independent simulation.
use crate::{
    check_view,
    day::{self, Day},
    decor, editor, guide, hud, land, light, locale, office, park, people, photo, render,
    ride::{self, Ride, Track},
    scene,
    second::{self, Second},
    sound,
    temple::{self, Temple},
    touch, walk,
};
use bevy::prelude::*;
use std::time::Duration;

pub struct GamePlugin;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Phase {
    Input,
    Layout,
    Operations,
    Simulation,
    Presentation,
    Interface,
    Save,
}

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        use Phase::*;
        let readout = || bevy::time::common_conditions::on_timer(Duration::from_millis(100));
        app.add_systems(
            Startup,
            (
                photo::setup_flash,
                ride::articulation::setup_drawbars,
                light::platform_lights,
                light::aisle_lenses,
                crate::console::setup,
                crate::merchandise::setup,
                sound::restore,
                park::setup,
                scene,
                hud::setup,
                check_view,
            ),
        )
        .configure_sets(
            Update,
            (
                Input,
                Layout,
                Operations,
                Simulation,
                Presentation,
                Interface,
                Save,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (touch::input, hud::click, walk::walk, ride::controls)
                .chain()
                .in_set(Input),
        )
        .add_systems(
            Update,
            (
                editor::update,
                land::update,
                decor::render,
                park::change_track,
                park::align_arch,
                temple::rebuild,
            )
                .chain()
                .in_set(Layout),
        )
        .add_plugins(OperationsPlugin)
        .add_systems(
            Update,
            (
                ride::camera,
                crate::console::update,
                crate::console::indicators,
                temple::animate,
                ride::duplicate,
                photo::update,
                sound::update,
                sound::persist,
                light::update,
                crate::sky::update,
                render::update,
                crate::park::smooth_leaves,
                ride::animate,
                ride::articulation::drawbars,
                crate::lamps::update,
                people::update.run_if(|| std::env::var_os("COASTER_NO_PEOPLE").is_none()),
            )
                .chain()
                .in_set(Presentation),
        )
        .add_systems(
            Update,
            (
                hud::status.run_if(readout()),
                (hud::info, guide::update).chain().run_if(readout()),
                (hud::menu, hud::fit_menu, touch::draw, locale::title)
                    .chain()
                    .run_if(|| std::env::var_os("COASTER_NO_HUD").is_none()),
                hud::fps,
            )
                .chain()
                .in_set(Interface),
        )
        .add_systems(Update, office::save.in_set(Save));
    }
}

// This plugin needs no renderer, audio device, window or save directory.
// Keep just_pressed outside the tick loop, including on frames with no ticks.
struct OperationsPlugin;

impl Plugin for OperationsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, day::operate.in_set(Phase::Operations))
            .add_systems(
                Update,
                simulate.in_set(Phase::Simulation).after(Phase::Operations),
            );
    }
}

// Carry fractional ticks in integer units. Never round 1/120 s to whole
// nanoseconds per step. Bevy virtual time already bounds a stalled frame.
const HZ: u64 = 120;
const DT: f32 = 1. / HZ as f32;

#[derive(Default)]
struct Clock {
    fraction: u64,
}

impl Clock {
    fn steps(&mut self, delta: Duration) -> u64 {
        const UNITS: u64 = 1_000_000_000;
        self.fraction += u64::from(delta.subsec_nanos()) * HZ;
        let steps = delta.as_secs() * HZ + self.fraction / UNITS;
        self.fraction %= UNITS;
        steps
    }
}

struct ParkSimulation<'a> {
    track: &'a Track,
    day: &'a mut Day,
    ride: &'a mut Ride,
    second: &'a mut Second,
    temple: &'a mut Temple,
}

impl ParkSimulation<'_> {
    fn advance(&mut self, ticks: u64) {
        let day = &mut *self.day;
        let ride = &mut *self.ride;
        let track = self.track;
        if !day.office.sound.open {
            ride.motor = day.office.levels[0] > 0;
            ride.maintenance = day.office.power(6);
            ride.speed_level = day.office.levels[4];
        }
        for _ in 0..ticks {
            if !day.office.sound.open {
                let before = ride.distance;
                ride.tick(track, DT);
                if day.office.second && ride.state == ride::State::Running && ride.distance > before
                {
                    let space = track.train_gap(before, self.second.distance, day.office.extra);
                    ride.speed = second::limit(ride.speed, space, day.office.extra);
                    ride.distance = before + ride.speed * DT;
                }
            }
            if day.office.temple.is_some() {
                self.temple.step(day, DT);
            }
            if day.editor.is_none() && day.office.page < 10 && !day.office.sound.open {
                day.tick(DT, ride);
            }
            if day.office.second {
                self.second.step(track, ride, day, DT);
            }
        }
    }
}

fn simulate(
    time: Res<Time>,
    mut clock: Local<Clock>,
    track: Res<Track>,
    mut day: ResMut<Day>,
    mut ride: ResMut<Ride>,
    mut second: ResMut<Second>,
    mut temple: ResMut<Temple>,
) {
    ParkSimulation {
        track: &track,
        day: &mut day,
        ride: &mut ride,
        second: &mut second,
        temple: &mut temple,
    }
    .advance(clock.steps(time.delta()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_frames_and_stalls_preserve_elapsed_time() {
        let mut clock = Clock::default();
        assert_eq!(clock.steps(Duration::ZERO), 0);
        assert_eq!(clock.steps(Duration::from_millis(4)), 0);
        assert_eq!(clock.steps(Duration::from_millis(5)), 1);
        assert_eq!(clock.steps(Duration::from_millis(241)), 29);
        assert_eq!(clock.fraction, 0);
    }

    #[test]
    fn price_input_applies_once_during_a_slow_frame() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(200));
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyX);
        app.insert_resource(time)
            .insert_resource(keys)
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<walk::Walker>()
            .init_resource::<Track>()
            .init_resource::<Day>()
            .init_resource::<Ride>()
            .init_resource::<Second>()
            .init_resource::<Temple>()
            .add_plugins(OperationsPlugin);
        let price = app.world().resource::<Day>().price;
        app.update();
        assert_eq!(app.world().resource::<Day>().price, price + 5);
    }

    #[test]
    fn same_park_after_irregular_and_fast_frames() {
        let track = Track::default();
        let run = |frames: &[u64]| {
            let mut clock = Clock::default();
            let mut day = Day::default();
            let mut ride = Ride::default();
            let mut second = Second::default();
            let mut temple = Temple::default();
            day.office.second = true;
            ride.done = true;
            day.enter(&mut ride);
            assert!(day.visitors() > 0);
            ride.dispatch();
            for &ms in frames {
                ParkSimulation {
                    track: &track,
                    day: &mut day,
                    ride: &mut ride,
                    second: &mut second,
                    temple: &mut temple,
                }
                .advance(clock.steps(Duration::from_millis(ms)));
            }
            assert!(ride.distance > 0. && second.distance > 0. && day.elapsed > 10.);
            (
                ride.distance,
                ride.speed,
                second.distance,
                second.speed,
                day.elapsed,
                day.visitors(),
                day.coins,
            )
        };
        assert_eq!(run(&[4; 3000]), run(&[7, 13, 30, 200].repeat(48)));
    }
}
