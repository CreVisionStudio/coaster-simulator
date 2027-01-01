use crate::locale::text as tr;
// Play the original game's offline-rendered WAVs with Bevy's audio backend.
use crate::{
    day::{Boarding, Day, Phase, Place},
    hud::Action,
    photo::Album,
    ride::{Ride, State, Track, approach},
    second::Second,
    temple::Temple,
};
use bevy::{
    audio::{AudioSinkPlayback, Volume},
    prelude::*,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
const MUSIC: [&str; 3] = ["bgm0", "bgm1", "bgm2"];
const NAMES: [&str; 3] = ["朝の園路", "遺跡の昼下がり", "夕方の観覧車"];
#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub english: bool,
    /// Debug FPS readout in the corner (with the render-quality tier).
    #[serde(default)]
    pub show_fps: bool,
    pub volume: u8,
    muted: bool,
    #[serde(skip)]
    pub open: bool,
    #[serde(skip)]
    next: bool,
    #[serde(skip)]
    index: usize,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 80,
            english: false,
            show_fps: false,
            muted: false,
            open: false,
            next: false,
            index: 0,
        }
    }
}
#[derive(Clone, Copy)]
pub enum Op {
    Language,
    Fps,
    Toggle,
    Next,
    Mute,
    Volume(i16),
}
impl Settings {
    pub fn act(&mut self, op: Op) {
        match op {
            Op::Language => self.english = !self.english,
            Op::Fps => self.show_fps = !self.show_fps,
            Op::Toggle => self.open = !self.open,
            Op::Next => self.next = true,
            Op::Mute => self.muted = !self.muted,
            Op::Volume(v) => {
                self.volume = (self.volume as i16 + v).clamp(0, 100) as u8;
                if self.volume > 0 {
                    self.muted = false
                }
            }
        }
    }
    fn gain(&self, db: f32) -> Volume {
        Volume::Linear(if self.muted {
            0.
        } else {
            self.volume as f32 / 100. * 10f32.powf(db / 20.)
        })
    }
    pub fn rows(&self, rows: &mut Vec<(String, Option<Action>)>) {
        let en = self.english;
        rows.push((tr(en, "音量・言語設定").into(), None));
        rows.push((
            if self.english { "日本語" } else { "English" }.into(),
            Some(Action::Sound(Op::Language)),
        ));
        rows.push((
            local_fmt!(en, "音量設定　{}%", "Volume   {}%", self.volume),
            None,
        ));
        for (name, op) in [
            (tr(en, "音量 -"), Op::Volume(-10)),
            (tr(en, "音量 +"), Op::Volume(10)),
            (
                if self.muted {
                    tr(en, "ミュート中　M")
                } else {
                    tr(en, "ミュート　M")
                },
                Op::Mute,
            ),
        ] {
            rows.push((name.into(), Some(Action::Sound(op))))
        }
        rows.push((
            local_fmt!(
                en,
                "FPS表示　{}",
                "Show FPS   {}",
                if self.show_fps { "ON" } else { "OFF" }
            ),
            Some(Action::Sound(Op::Fps)),
        ));
        rows.push((format!("BGM　{}", tr(en, NAMES[self.index])), None));
        rows.push((tr(en, "次の曲").into(), Some(Action::Sound(Op::Next))));
        rows.push((tr(en, "戻る").into(), Some(Action::Sound(Op::Toggle))));
    }
}
#[derive(Component)]
pub struct Playing {
    clip: &'static str,
    db: f32,
    one_shot: bool,
    age: f32,
}
#[derive(Default)]
pub struct Mixer {
    clips: HashMap<&'static str, Handle<AudioSource>>,
    previous: Option<Snapshot>,
    timer: f32,
    fade: i8,
    db: f32,
    cheer: f32,
    pedal: f32,
}
#[derive(Default)]
struct Snapshot {
    phase: Phase,
    state: State,
    mode: Boarding,
    coins: i32,
    level: i32,
    checked: usize,
    gate: f32,
    complaint: bool,
    photo: [bool; 3],
    fault: bool,
    lowered: usize,
}
impl Snapshot {
    fn effects(&self, old: &Self) -> Vec<(&'static str, f32)> {
        let mut out = vec![];
        if self.phase != old.phase {
            match self.phase {
                Phase::Open => out.push(("open_jingle", -5.)),
                Phase::Summary => out.push(("day_end", -5.)),
                _ => {}
            }
        }
        if self.state != old.state {
            match self.state {
                State::Running => out.push(("dispatch", -5.)),
                State::Arrived => out.push(("arrive", -6.)),
                _ => {}
            }
        }
        if self.coins > old.coins {
            out.push(("coin", -8.))
        } else if self.coins < old.coins && self.phase == Phase::Management {
            out.push(("purchase", -5.))
        }
        if self.level > old.level {
            out.push(("levelup", -5.))
        }
        if self.gate != old.gate {
            out.push((
                if self.gate > old.gate {
                    "gate_open"
                } else {
                    "gate_close"
                },
                -8.,
            ))
        }
        if self.mode != old.mode {
            match self.mode {
                Boarding::Dispatch => out.extend([("signal_buzzer", -6.), ("announce", -7.)]),
                Boarding::Signal => out.push(("bar_all", -8.)),
                _ => {}
            }
        }
        if self.checked > old.checked {
            out.push(("bar_check", -9.))
        }
        if self.lowered > old.lowered {
            out.push(("bar_ratchet", -8.))
        }
        if self.fault && !old.fault {
            out.push(("bar_rattle", -7.))
        }
        if self.complaint && !old.complaint {
            out.push(("complaint", -7.))
        }
        if (0..3).any(|i| self.photo[i] && !old.photo[i]) {
            out.push(("photo", -7.))
        }
        out
    }
}
impl Mixer {
    fn play(
        &mut self,
        commands: &mut Commands,
        sources: &mut Assets<AudioSource>,
        settings: &Settings,
        clip: &'static str,
        db: f32,
        once: bool,
    ) {
        let handle = self.clips.entry(clip).or_insert_with(|| {
            sources.add(AudioSource {
                bytes: std::fs::read(format!("data/sound/{clip}.wav"))
                    .expect("Run prepare.sh to export audio")
                    .into(),
            })
        });
        let mode = if once {
            PlaybackSettings::DESPAWN
        } else {
            PlaybackSettings::LOOP
        };
        commands.spawn((
            AudioPlayer::new(handle.clone()),
            mode.with_volume(settings.gain(db)),
            Playing {
                clip,
                db,
                one_shot: once,
                age: 0.,
            },
        ));
    }
    fn music(&mut self, s: &mut Settings, dt: f32) {
        if self.timer == 0. && self.fade == 0 {
            self.timer = duration(s.index);
            self.db = -15.
        }
        if s.next {
            self.fade = -1;
            s.next = false
        }
        match self.fade {
            -1 => {
                self.db = approach(self.db, -42., dt * 22.);
                if self.db <= -41.0 {
                    self.db = -42.;
                    s.index = (s.index + 1) % 3;
                    self.fade = 1;
                    self.timer = duration(s.index)
                }
            }
            1 => {
                self.db = approach(self.db, -15., dt * 22.);
                if self.db >= -15.1 {
                    self.db = -15.;
                    self.fade = 0
                }
            }
            _ => {
                self.timer -= dt;
                if self.timer <= 0. {
                    self.fade = -1
                }
            }
        }
    }
}
fn duration(i: usize) -> f32 {
    3840. / [112., 96., 84.][i] + rand_offset()
}
fn rand_offset() -> f32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as f32
        * 8e-9
}
pub fn update(
    mut commands: Commands,
    mut d: ResMut<Day>,
    mouse: Res<ButtonInput<MouseButton>>,
    r: Res<Ride>,
    track: Res<Track>,
    annex: Res<Temple>,
    second: Res<Second>,
    album: Res<Album>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut mixer: Local<Mixer>,
    mut playing: Query<(Entity, &mut Playing, Option<&mut AudioSink>)>,
    buttons: Query<
        &bevy::ui::DeprecatedInteraction,
        (With<Action>, Changed<bevy::ui::DeprecatedInteraction>),
    >,
) {
    let dt = time.delta_secs();
    let now = Snapshot {
        phase: d.phase,
        state: r.state,
        mode: d.mode,
        coins: d.coins,
        level: d.level(),
        checked: d.checked.iter().filter(|b| **b).count(),
        gate: r.gate_target,
        complaint: d.office.complaint > 0.,
        photo: album.taken,
        fault: r.fault > 0.,
        lowered: r.bars.iter().filter(|x| **x > 0.9).count(),
    };
    let mut effects = mixer
        .previous
        .as_ref()
        .map_or_else(Vec::new, |old| now.effects(old));
    mixer.previous = Some(now);
    if mouse.just_pressed(MouseButton::Left) && d.office.page == 11 && d.office.palette.denied() {
        effects.push(("denied", -12.));
    }
    if buttons
        .iter()
        .any(|x| *x == bevy::ui::DeprecatedInteraction::Pressed)
    {
        effects.push(("click", -10.))
    }
    // Master volume applies to both existing sinks and new playback.
    if keys.just_pressed(KeyCode::KeyM) {
        d.office.sound.act(Op::Mute)
    }
    if d.office.sound.open && keys.just_pressed(KeyCode::Escape) {
        d.office.sound.open = false
    }
    mixer.pedal -= dt;
    mixer.cheer -= dt;
    if r.pedal && keys.just_pressed(KeyCode::Space) && mixer.pedal <= 0. {
        effects.push(("pedal", -9.));
        mixer.pedal = 0.08
    }
    if r.state == State::Running
        && r.speed > 5.2
        && r.distance > track.end
        && mixer.cheer <= 0.
        && d.people
            .iter()
            .any(|g| g.place == Place::Seated && !g.second)
    {
        effects.push(("cheer", (-14. + r.speed * 0.9).clamp(-14., -3.)));
        mixer.cheer = 3.2
    }
    let speed = r.speed.max(second.speed * 0.8).max(annex.ride.speed * 0.7);
    let moving = matches!(d.phase, Phase::Open | Phase::Before) && speed > 0.4;
    let lift = r.state == State::Running
        && (track.start..track.end).contains(&r.distance)
        && r.speed > 0.15;
    let s = &mut d.office.sound;
    mixer.music(s, dt);
    let loops = [
        (MUSIC[s.index], mixer.db, 1.),
        (
            "run",
            if moving {
                (-27. + speed * 2.).clamp(-27., -10.)
            } else {
                -60.
            },
            (0.72 + speed * 0.085).clamp(0.72, 1.45),
        ),
        (
            if r.motor { "motor" } else { "lift" },
            if !lift {
                -60.
            } else if r.motor {
                -21.
            } else {
                -16.
            },
            (0.8 + r.speed * 0.14).clamp(0.8, 1.3),
        ),
    ];
    let mut live = [false; 3];
    for (entity, mut p, sink) in &mut playing {
        p.age += dt;
        if p.one_shot && p.age > 2. && sink.is_none() {
            commands.entity(entity).try_despawn();
            continue;
        }
        let mut speed = 1.;
        if !p.one_shot {
            let Some(i) = loops.iter().position(|v| v.0 == p.clip) else {
                commands.entity(entity).try_despawn();
                continue;
            };
            live[i] = true;
            let (_, target, pitch) = loops[i];
            speed = pitch;
            p.db = if i == 0 {
                target
            } else {
                approach(p.db, target, 26. * dt)
            };
            if p.db <= -59. && target <= -59. {
                commands.entity(entity).try_despawn();
                continue;
            }
        }
        if let Some(mut sink) = sink {
            sink.set_volume(s.gain(p.db));
            sink.set_speed(speed);
        }
    }
    for (i, (clip, db, _)) in loops.into_iter().enumerate() {
        if !live[i] && db > -59. {
            mixer.play(
                &mut commands,
                &mut sources,
                s,
                clip,
                if i == 0 { db } else { -60. },
                false,
            )
        }
    }
    for (clip, db) in effects {
        mixer.play(&mut commands, &mut sources, s, clip, db, true)
    }
}
#[test]
fn original_audio_decodes() {
    use bevy::audio::Decodable;
    let mut count = 0;
    for file in std::fs::read_dir("data/sound").unwrap() {
        let file = file.unwrap().path();
        if file.extension().unwrap() != "wav" {
            continue;
        }
        let src = AudioSource {
            bytes: std::fs::read(file).unwrap().into(),
        };
        assert!(src.decoder().any(|s| s.abs() > 0.001));
        count += 1;
    }
    assert_eq!(count, 27)
}
#[test]
fn fps_toggle_defaults_off_and_persists() {
    let mut settings = Settings::default();
    assert!(!settings.show_fps);
    settings.act(Op::Fps);
    assert!(settings.show_fps);
    let bytes = serde_json::to_vec(&settings).unwrap();
    let restored: Settings = serde_json::from_slice(&bytes).unwrap();
    assert!(restored.show_fps);
    // Settings files saved before this option existed still load.
    let old: Settings =
        serde_json::from_slice(br#"{"english":true,"volume":50,"muted":false}"#).unwrap();
    assert!(!old.show_fps);
}
#[test]
fn mixer_transitions() {
    let mut settings = Settings::default();
    settings.act(Op::Mute);
    assert_eq!(settings.gain(0.).to_linear(), 0.);
    settings.act(Op::Volume(-10));
    assert_eq!(settings.gain(0.).to_linear(), 0.7);
    let mut mixer = Mixer::default();
    settings.act(Op::Next);
    for _ in 0..30 {
        mixer.music(&mut settings, 0.1)
    }
    assert_eq!(settings.index, 1);
    assert_eq!(mixer.db, -15.);
    let now = Snapshot {
        gate: 1.,
        photo: [false, true, false],
        ..default()
    };
    assert_eq!(now.effects(&Snapshot::default()).len(), 2);
    assert!(now.effects(&now).is_empty());
}

// Settings may be changed before opening. Do not advance the day when saving them.
pub fn restore(mut d: ResMut<Day>) {
    if std::env::var_os("COASTER_SHOT").is_none()
        && let Ok(bytes) = std::fs::read(crate::office::path().with_file_name("sound.json"))
        && let Ok(s) = serde_json::from_slice::<Settings>(&bytes)
        && s.volume <= 100
    {
        d.office.sound = s
    }
    for arg in std::env::args() {
        match arg.as_str() {
            "--lang=en" => d.office.sound.english = true,
            "--lang=ja" => d.office.sound.english = false,
            "--fps=on" => d.office.sound.show_fps = true,
            "--fps=off" => d.office.sound.show_fps = false,
            _ => {}
        }
    }
}
pub fn persist(
    d: Res<Day>,
    session: Option<Res<crate::office::SaveSession>>,
    mut last: Local<Option<(u8, bool, bool, bool)>>,
) {
    let Some(session) = session else { return; };
    let s = &d.office.sound;
    let values = (s.volume, s.muted, s.english, s.show_fps);
    if last
        .replace(values)
        .is_none_or(|previous| previous == values)
        || std::env::var_os("COASTER_SHOT").is_some()
    {
        return;
    }
    let path = session.path.with_file_name("sound.json");
    let tmp = path.with_extension("tmp");
    if let Err(err) = std::fs::create_dir_all(path.parent().unwrap())
        .and_then(|_| std::fs::write(&tmp, serde_json::to_vec(s).unwrap()))
        .and_then(|_| std::fs::rename(tmp, path))
    {
        eprintln!("Sound settings: {err}")
    }
}
