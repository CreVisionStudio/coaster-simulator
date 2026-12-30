//! Separate pointers for walking, looking and editing. Coordinates are logical pixels.
use crate::{
    day::{Boarding, Day, Phase, Place},
    hud::Face,
    ride::{Ride, State, Track},
    sound::Op,
    walk::Walker,
};
use bevy::{input::touch::TouchPhase, prelude::*};
#[derive(Default, Resource)]
pub struct Pad {
    pub enabled: bool,
    pub stick: Vec2,
    pub info: bool,
    pub aim: Option<Vec2>,
    pub place: bool,
    pub remove: bool,
    pub edit: Option<Vec2>,
    pub start: bool,
    origin: Vec2,
    walking: Option<u64>,
    look: Option<Finger>,
    drag: Option<Finger>,
    pinch: Option<(u64, Vec2)>,
    editor: Option<u64>,
    radial: bool,
    buttons: Vec<ButtonDef>,
}
struct Finger {
    id: u64,
    start: Vec2,
    last: Vec2,
    time: f64,
    moved: bool,
}
impl Finger {
    fn new(id: u64, p: Vec2, time: f64) -> Self {
        Self {
            id,
            start: p,
            last: p,
            time,
            moved: false,
        }
    }
    fn tap(&self, p: Vec2, time: f64) -> bool {
        self.start.distance(p) < 20. && time - self.time < 0.45
    }
}
impl Pad {
    pub fn velocity(&self) -> Vec3 {
        let m = self.stick.length();
        let speed = (m / 0.8).min(1.) * 2.9 + ((m - 0.8) / 0.2).clamp(0., 1.) * 1.7;
        Vec3::new(self.stick.x, 0., self.stick.y).normalize_or_zero() * speed
    }
    fn clear(&mut self) {
        self.stick = Vec2::ZERO;
        self.walking = None;
        self.look = None;
        self.drag = None;
        self.pinch = None;
        self.edit = None;
        self.editor = None;
    }
}
#[derive(Clone, Copy, PartialEq)]
struct ButtonDef {
    rect: Rect,
    title: &'static str,
}
fn buttons(d: &Day, r: &Ride, size: Vec2, radial: bool) -> Vec<ButtonDef> {
    let mut list = vec![];
    let (w, h) = (size.x, size.y);
    let mut add = |x, y, width, height, title| {
        list.push(ButtonDef {
            rect: Rect::from_corners(Vec2::new(x, y), Vec2::new(x + width, y + height)),
            title,
        })
    };
    if d.office.page >= 10 {
        let width = ((w - 450.) / 8.).clamp(40., 91.);
        for (i, label) in ["配置", "撤去", "回転", "Q", "E", "+", "-", "終了"]
            .into_iter()
            .enumerate()
        {
            add(12. + width * i as f32, h - 77., width - 4., 60., label)
        }
        return list;
    }
    if d.editor.is_some() || d.office.sound.open || d.office.complaint > 0. {
        return list;
    }
    for (i, label) in ["Info", "音量 -", "音量 +", "ミュート"]
        .into_iter()
        .enumerate()
    {
        add(w - 344. + 82. * i as f32, 10., 78., 49., label)
    }
    if r.pedal {
        add(w - 230., h - 230., 196., 196., "連打");
        return list;
    }
    if r.state == State::Running {
        add(
            w - 226.,
            h - 150.,
            192.,
            72.,
            if r.front { "戻る" } else { "先頭視点" },
        )
    }
    if !matches!(d.phase, Phase::Before | Phase::Open) || d.selected.is_some() {
        return list;
    }
    if r.state != State::Waiting || d.phase == Phase::Open {
        add(w - 226., h - 238., 76., 76., "操作");
        if radial {
            for (i, label) in ["Info", "音量 +", "音量 -", "ミュート", "先頭視点", "閉じる"]
                .into_iter()
                .enumerate()
            {
                let angle = std::f32::consts::TAU * i as f32 / 6.;
                add(
                    w * 0.72 + 128. * angle.sin() - 52.,
                    h * 0.55 - 128. * angle.cos() - 30.,
                    104.,
                    60.,
                    label,
                )
            }
        }
    }
    list
}
fn pick(
    p: Vec2,
    d: &mut Day,
    r: &mut Ride,
    w: &Walker,
    t: &Track,
    camera: &Camera,
    xf: &GlobalTransform,
    window_size: Vec2,
) {
    // Project into window pixels: the camera renders to a scaled
    // offscreen target, so raw viewport coords shrink toward the
    // top-left and never match the touch position at Eco/Low.
    let dist = |pos| {
        crate::render::world_to_window(camera, xf, pos, window_size)
            .map_or(f32::INFINITY, |pt| pt.distance(p))
    };
    if w.pos.distance(Vec3::new(8.6, 3.2, 2.6)) < 3.4
        && let Some((id, _)) = t
            .buttons
            .iter()
            .map(|(id, pos)| (id, dist(*pos)))
            .filter(|(_, v)| *v < 84.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    {
        if d.phase == Phase::Before {
            match id.as_str() {
                "dispatch" if !r.done && r.state == State::Waiting => r.dispatch(),
                "gate_open" if r.state == State::Arrived => {
                    r.state = State::Waiting;
                    r.done = true
                }
                _ => {}
            }
        } else {
            d.panel(id, r)
        }
        return;
    }
    if d.phase != Phase::Open {
        return;
    }
    if d.mode == Boarding::Guide {
        d.selected = d
            .people
            .iter()
            .filter(|g| g.place == Place::Waiting)
            .map(|g| (g.group, dist(g.pos + Vec3::Y * 1.1)))
            .filter(|(_, v)| *v < 96.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
    } else if let Some((s, _)) = (0..d.capacity())
        .filter(|&s| (!d.checked[s] || d.loose == Some(s)) && r.bars[d.bar_index(s)] >= 0.7)
        .filter_map(|s| {
            let pos = d.bar_pos(s);
            (w.pos.distance(pos) <= 3.4 && dist(pos) < 84.).then_some((s, dist(pos)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
    {
        d.inspect(s)
    }
}
pub fn input(
    mut events: MessageReader<TouchInput>,
    mut pad: ResMut<Pad>,
    mut d: ResMut<Day>,
    mut r: ResMut<Ride>,
    mut w: ResMut<Walker>,
    track: Res<Track>,
    window: Single<&Window>,
    cam: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    time: Res<Time>,
    mut init: Local<bool>,
) {
    if !*init {
        *init = true;
        pad.enabled = std::env::args().any(|a| a == "--touch")
            || std::env::var_os("COASTER_SHOT").is_some()
                && std::env::var_os("CHECK_TOUCH").is_some();
    }
    pad.info = false;
    pad.start = false;
    pad.place = false;
    pad.remove = false;
    if d.editor.is_none() {
        pad.editor = None;
        pad.edit = None;
    }
    if d.office.page < 10 {
        pad.aim = None;
        pad.drag = None;
        pad.pinch = None
    }
    if d.selected.is_some()
        || d.office.complaint > 0.
        || r.pedal
        || r.front
        || d.office.sound.open
        || !window.focused
    {
        pad.clear()
    }
    if !matches!(d.phase, Phase::Open | Phase::Before) {
        pad.walking = None;
        pad.stick = Vec2::ZERO;
        pad.look = None;
    }
    let size = window.size();
    let now = time.elapsed_secs_f64();
    for e in events.read() {
        pad.enabled = true;
        let id = e.id;
        let p = e.position;
        match e.phase {
            TouchPhase::Started => {
                if let Some(label) = pad
                    .buttons
                    .iter()
                    .rev()
                    .find(|b| b.rect.contains(p))
                    .map(|b| b.title)
                {
                    match label {
                        "連打" => r.mash = 0.,
                        "先頭視点" | "戻る" if r.state == State::Running && !r.pedal => {
                            r.front = !r.front
                        }
                        "Info" => pad.info = true,
                        "音量 +" => d.office.sound.act(Op::Volume(10)),
                        "音量 -" => d.office.sound.act(Op::Volume(-10)),
                        "ミュート" => d.office.sound.act(Op::Mute),
                        "操作" | "閉じる" => pad.radial = !pad.radial,
                        "配置" => pad.place = true,
                        "撤去" => pad.remove = true,
                        "回転" => d.office.palette.rotate(),
                        "Q" => d.office.tools.yaw -= std::f32::consts::FRAC_PI_8,
                        "E" => d.office.tools.yaw += std::f32::consts::FRAC_PI_8,
                        "+" => d.office.tools.height = (d.office.tools.height * 0.82).max(14.),
                        "-" => d.office.tools.height = (d.office.tools.height * 1.22).min(70.),
                        "終了" => d.office.page = 0,
                        _ => {}
                    }
                    continue;
                }
                if (d.phase != Phase::Open && r.state == State::Waiting
                    || d.selected.is_some()
                    || d.office.complaint > 0.)
                    && p.x > size.x - 430.
                {
                    continue;
                }
                if d.editor.is_some() {
                    if pad.editor.is_none() {
                        pad.editor = Some(id);
                        pad.edit = Some(p);
                        pad.start = true
                    }
                    continue;
                }
                if d.office.page >= 10 {
                    if pad.drag.is_none() {
                        pad.drag = Some(Finger::new(id, p, now));
                        pad.aim = Some(p)
                    } else if pad.pinch.is_none() {
                        pad.pinch = Some((id, p));
                    }
                    continue;
                }
                if d.office.sound.open
                    || d.selected.is_some()
                    || r.pedal
                    || !matches!(d.phase, Phase::Before | Phase::Open)
                {
                    continue;
                }
                if p.x < size.x * 0.45 && p.y > size.y * 0.35 && pad.walking.is_none() && !r.front {
                    pad.walking = Some(id);
                    pad.origin = Vec2::new(
                        p.x.clamp(96., (size.x * 0.42).max(96.)),
                        p.y.clamp(size.y * 0.45, (size.y - 96.).max(size.y * 0.45)),
                    );
                    pad.stick = Vec2::ZERO;
                } else if pad.look.is_none() {
                    pad.look = Some(Finger::new(id, p, now))
                }
            }
            TouchPhase::Moved => {
                if pad.walking == Some(id) {
                    pad.stick = ((p - pad.origin) / 84.).clamp_length_max(1.)
                } else if pad.editor == Some(id) {
                    pad.edit = Some(p)
                } else if let Some(f) = pad.look.as_mut().filter(|f| f.id == id) {
                    let delta = p - f.last;
                    f.last = p;
                    w.yaw -= delta.x * 0.0042;
                    w.pitch = (w.pitch - delta.y * 0.0042).clamp(-1.25, 1.25)
                } else if let Some((pin, prev)) = pad.pinch
                    && let Some(first) = pad.drag.as_ref()
                    && (id == pin || id == first.id)
                {
                    let old = prev.distance(first.last);
                    let new = if id == pin {
                        p.distance(first.last)
                    } else {
                        p.distance(prev)
                    };
                    if old > 1. && new > 1. {
                        d.office.tools.height = (d.office.tools.height * old / new).clamp(14., 70.)
                    }
                    if id == pin {
                        pad.pinch = Some((id, p))
                    } else {
                        pad.drag.as_mut().unwrap().last = p
                    }
                } else if let Some(f) = pad.drag.as_mut().filter(|f| f.id == id) {
                    f.moved |= p.distance(f.start) > 14.;
                    if f.moved {
                        let v = f.last - p;
                        let a = &mut d.office.tools;
                        a.focus +=
                            Quat::from_rotation_y(a.yaw) * Vec3::new(v.x, 0., v.y) * a.height
                                / 620.;
                    }
                    f.last = p;
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                if pad.editor == Some(id) {
                    pad.edit = None;
                    pad.editor = None
                }
                if pad.walking == Some(id) {
                    pad.walking = None;
                    pad.stick = Vec2::ZERO
                }
                if pad.pinch.is_some_and(|v| v.0 == id) {
                    pad.pinch = None
                }
                if pad.drag.as_ref().is_some_and(|f| f.id == id) {
                    pad.drag = None;
                    pad.pinch = None
                }
                if pad.look.as_ref().is_some_and(|f| f.id == id)
                    && let Some(f) = pad.look.take()
                    && e.phase == TouchPhase::Ended
                    && f.tap(p, now)
                {
                    pick(p, &mut d, &mut r, &w, &track, cam.0, cam.1, size)
                }
            }
        }
    }
}
#[derive(Component)]
pub struct Overlay;
#[derive(Component)]
pub struct Stick(bool);
pub fn draw(
    mut last_lang: Local<bool>,
    mut commands: Commands,
    mut pad: ResMut<Pad>,
    d: Res<Day>,
    r: Res<Ride>,
    win: Single<&Window>,
    font: Res<Face>,
    old: Query<Entity, With<Overlay>>,
    mut stick: Query<(&Stick, &mut Node), Without<crate::guide::Card>>,
    mut card: Single<&mut Node, With<crate::guide::Card>>,
) {
    if !pad.enabled {
        return;
    }
    if card.bottom != Val::Auto {
        card.bottom = Val::Auto;
        card.top = px(68)
    }
    let size = win.size();
    let center = if pad.walking.is_some() {
        pad.origin
    } else {
        Vec2::new(150., size.y - 158.)
    };
    let walk = matches!(d.phase, Phase::Before | Phase::Open)
        && !r.pedal
        && !r.front
        && !d.office.sound.open
        && d.selected.is_none();
    for (s, mut node) in &mut stick {
        let radius = if s.0 { 37. } else { 84. };
        let pos = if s.0 {
            center + 56. * pad.stick
        } else {
            center
        };
        node.left = px(pos.x - radius);
        node.top = px(pos.y - radius);
        node.display = if walk { Display::Flex } else { Display::None }
    }
    if stick.is_empty() {
        for knob in [false, true] {
            let radius = if knob { 37. } else { 84. };
            commands.spawn((
                Stick(knob),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(center.x - radius),
                    top: px(center.y - radius),
                    width: px(radius * 2.),
                    height: px(radius * 2.),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(if knob {
                    Color::srgba(1., 0.94, 0.76, 0.78)
                } else {
                    Color::srgba(0.12, 0.08, 0.04, 0.55)
                }),
            ));
        }
    }
    let layout = buttons(&d, &r, size, pad.radial);
    if layout == pad.buttons && *last_lang == d.office.sound.english {
        return;
    }
    for e in &old {
        commands.entity(e).despawn()
    }
    pad.buttons = layout;
    *last_lang = d.office.sound.english;
    for b in &pad.buttons {
        commands
            .spawn((
                Overlay,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(b.rect.min.x),
                    top: px(b.rect.min.y),
                    width: px(b.rect.width()),
                    height: px(b.rect.height()),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BackgroundColor(if b.title == "連打" {
                    Color::srgb(0.88, 0.35, 0.08)
                } else {
                    Color::srgba(0.37, 0.24, 0.13, 0.94)
                }),
            ))
            .with_children(|p| {
                p.spawn((
                    Text::new(crate::locale::text(*last_lang, b.title)),
                    TextFont {
                        font: font.0.clone().into(),
                        font_size: FontSize::Px(if b.title == "連打" { 36. } else { 16. }),
                        ..default()
                    },
                ));
            });
    }
}
#[test]
fn analog_motion_and_tap() {
    let mut pad = Pad::default();
    pad.stick = Vec2::new(0., -0.8);
    assert_eq!(pad.velocity().z, -2.9);
    pad.stick = Vec2::X;
    assert_eq!(pad.velocity().x, 4.6);
    let f = Finger::new(7, Vec2::ZERO, 1.);
    assert!(f.tap(Vec2::X, 1.1));
    assert!(!f.tap(Vec2::X, 1.5));
    assert!(!f.tap(Vec2::new(21., 0.), 1.2));
    pad.clear();
    assert_eq!(pad.velocity(), Vec3::ZERO)
}
#[test]
fn two_fingers_pan_pinch_and_cancel() {
    let mut app = App::new();
    app.add_message::<TouchInput>()
        .init_resource::<Pad>()
        .init_resource::<Day>()
        .init_resource::<Ride>()
        .init_resource::<Walker>()
        .init_resource::<Track>()
        .init_resource::<Time>()
        .add_systems(Update, input);
    let window = app
        .world_mut()
        .spawn(Window {
            focused: true,
            ..default()
        })
        .id();
    app.world_mut().spawn((
        Camera3d::default(),
        Camera::default(),
        GlobalTransform::default(),
    ));
    let send = |app: &mut App, id, phase, x, y| {
        app.world_mut().write_message(TouchInput {
            window,
            id,
            phase,
            position: Vec2::new(x, y),
            force: None,
        });
        app.update();
    };
    use TouchPhase::*;
    send(&mut app, 1, Started, 140., 500.);
    send(&mut app, 2, Started, 650., 300.);
    send(&mut app, 1, Moved, 224., 500.);
    let yaw = app.world().resource::<Walker>().yaw;
    send(&mut app, 2, Moved, 720., 300.);
    assert!(app.world().resource::<Walker>().yaw < yaw);
    assert_eq!(app.world().resource::<Pad>().stick, Vec2::X);
    send(&mut app, 1, Canceled, 224., 500.);
    send(&mut app, 2, Ended, 720., 300.);
    assert_eq!(app.world().resource::<Pad>().stick, Vec2::ZERO);
    {
        let mut d = app.world_mut().resource_mut::<Day>();
        d.phase = Phase::Management;
        d.office.page = 10;
    }
    send(&mut app, 3, Started, 200., 200.);
    send(&mut app, 4, Started, 300., 200.);
    send(&mut app, 4, Moved, 400., 200.);
    assert_eq!(app.world().resource::<Day>().office.tools.height, 20.);
    send(&mut app, 4, Ended, 400., 200.);
    send(&mut app, 3, Moved, 240., 200.);
    assert!(app.world().resource::<Day>().office.tools.focus.x < 0.);
}
