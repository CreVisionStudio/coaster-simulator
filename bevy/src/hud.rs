use crate::day::{Boarding, Day, Phase};
use crate::{
    ride::{Ride, State, Track},
    walk::Walker,
};
use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
#[derive(Resource)]
pub struct Face(Handle<Font>);
#[derive(Component)]
pub struct Status;
pub fn setup(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let font = fonts.add(Font::from_bytes(std::fs::read("data/font.otf").unwrap()));
    commands.insert_resource(Face(font.clone()));
    for (text, top) in [("", 12.), ("+", 344.)] {
        let mut node = commands.spawn(Node {
            position_type: PositionType::Absolute,
            top: px(top),
            width: percent(100.),
            justify_content: JustifyContent::Center,
            ..default()
        });
        node.with_children(|parent| {
            let mut label = parent.spawn((
                Text::new(text),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(18.),
                    ..default()
                },
                Node {
                    padding: UiRect::axes(px(14), px(5)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.08, 0.05, 0.03, 0.8)),
            ));
            if text.is_empty() {
                label.insert(Status);
            }
        });
    }
}
pub fn status(
    d: Res<Day>,
    t: Res<Track>,
    r: Res<Ride>,
    w: Res<Walker>,
    mut label: Single<&mut Text, With<Status>>,
) {
    let message = match r.state {
        State::Waiting if r.done => "試走完了",
        State::Waiting => "開園前　 T  テスト走行",
        State::Running if r.stopped => "停止中　Space 連打で再開",
        State::Running if r.pedal => "巻き上げ中　Space 連打",
        State::Running => "走行中　 C  先頭車両視点",
        State::Arrived => "帰着　操作盤でゲートを開けてください",
    };
    let target = match t.button(&w) {
        "gate_open" => "ゲート開",
        "gate_close" => "ゲート閉",
        "dispatch" => "発車",
        "signal" => "合図",
        _ => "",
    };
    let mut hint = message.to_owned();
    if d.phase == Phase::Open {
        hint = match d.mode {
            Boarding::Guide => format!(
                "待ち列 {}人　案内済 {}/8　{}",
                d.waiting(),
                d.staged(),
                if d.aim(&w).is_some() {
                    "E 案内"
                } else if d.staged() > 0 {
                    "ゲートを開ける"
                } else {
                    "待ち列のグループに照準を合わせて E"
                }
            ),
            Boarding::Boarding => "乗車中".into(),
            Boarding::Close => "全員乗車　ゲートを閉める".into(),
            Boarding::Check => format!(
                "E バー確認 {}/8　{}",
                d.checked.iter().filter(|v| **v).count(),
                if d.bar_aim(&w).is_some() {
                    "確認可能"
                } else {
                    ""
                }
            ),
            Boarding::Signal => "操作盤で合図".into(),
            Boarding::Dispatch => "合図済み　発車".into(),
            Boarding::Moving => {
                if r.fault > 0. && r.distance > 5. {
                    "安全バーの未施錠で一時停止".into()
                } else {
                    message.into()
                }
            }
            Boarding::Exit => "降車中".into(),
        };
        if d.loose.is_some_and(|s| d.checked[s]) {
            hint.push_str("　未施錠 もう一度 E");
        }
    } else if d.phase != Phase::Before {
        hint.clear();
    }
    let minutes = 540 + (d.elapsed * 480. / 360.).min(480.) as usize;
    let value = format!(
        "{}日目　{:02}:{:02}　{} コイン　評判 Lv{}　｜　{}　{}",
        d.number,
        minutes / 60,
        minutes % 60,
        d.coins,
        d.level(),
        hint,
        target
    );
    if label.0 != value {
        label.0 = value;
    }
}
#[derive(Component)]
pub struct Panel;
#[derive(Component, Clone, Copy)]
pub enum Action {
    Test,
    Enter,
    Fare(i32),
    Guide(usize),
    Cancel,
    Priority,
}
pub fn click(
    mut d: ResMut<Day>,
    mut r: ResMut<Ride>,
    items: Query<
        (&Action, &bevy::ui::DeprecatedInteraction),
        Changed<bevy::ui::DeprecatedInteraction>,
    >,
) {
    for (a, state) in &items {
        if *state != bevy::ui::DeprecatedInteraction::Pressed {
            continue;
        }
        match *a {
            Action::Test => r.dispatch(),
            Action::Enter => d.enter(&mut r),
            Action::Fare(n) => d.fare(n),
            Action::Guide(n) => d.assign(n),
            Action::Cancel => d.selected = None,
            Action::Priority => d.priority = !d.priority,
        }
    }
}
pub fn menu(
    mut commands: Commands,
    mut cursor: Single<&mut CursorOptions>,
    d: Res<Day>,
    r: Res<Ride>,
    font: Res<Face>,
    old: Query<Entity, With<Panel>>,
    mut previous: Local<String>,
) {
    let mut rows: Vec<(String, Option<Action>)> = vec![];
    let mut fare = || {
        rows.push((
            format!("乗車料金　{} コイン　（標準 {}）", d.price, d.standard()),
            None,
        ));
        rows.push(("− 5".into(), Some(Action::Fare(-5))));
        rows.push(("＋ 5".into(), Some(Action::Fare(5))));
    };
    if let Some(id) = d.selected {
        rows.push(("グループ案内".into(), None));
        rows.push((
            format!(
                "{}人を何号車に案内しますか？",
                d.people.iter().filter(|g| g.group == id).count()
            ),
            None,
        ));
        for i in 0..4 {
            rows.push((format!("{} 号車", i + 1), Some(Action::Guide(i))));
        }
        rows.push(("やめる".into(), Some(Action::Cancel)));
    } else {
        match d.phase {
            Phase::Before if r.state == State::Waiting => {
                fare();
                rows.insert(0, (format!("{}日目　開園前", d.number), None));
                rows.insert(
                    1,
                    (format!("本日の来客見込み　約 {} 人", d.expected()), None),
                );
                if !r.done {
                    rows.push(("テスト走行する　T".into(), Some(Action::Test)));
                }
                rows.push((
                    if r.done {
                        "開園する　Enter"
                    } else {
                        "開園する（テスト走行が先です）"
                    }
                    .into(),
                    r.done.then_some(Action::Enter),
                ));
            }
            Phase::Summary => {
                rows.push((format!("{}日目　閉園", d.number), None));
                rows.push((
                    format!("来客 {} 人　乗車 {} 人", d.people.len(), d.riders),
                    None,
                ));
                rows.push((format!("本日の収入　{} コイン", d.income), None));
                rows.push(("管理へ進む　Enter".into(), Some(Action::Enter)));
            }
            Phase::Management => {
                fare();
                rows.insert(0, ("閉園後　管理".into(), None));
                rows.push((
                    format!("優先パス　{}", if d.priority { "販売中" } else { "停止中" }),
                    Some(Action::Priority),
                ));
                rows.push(("次の日へ　Enter".into(), Some(Action::Enter)));
            }
            _ => {}
        }
    }
    let key = rows
        .iter()
        .map(|(s, _)| s.as_str())
        .collect::<Vec<_>>()
        .join("|");
    if *previous == key {
        return;
    }
    *previous = key;
    for e in &old {
        commands.entity(e).despawn();
    }
    cursor.visible = !rows.is_empty();
    cursor.grab_mode = if cursor.visible {
        CursorGrabMode::None
    } else {
        CursorGrabMode::Locked
    };
    if rows.is_empty() {
        return;
    }
    commands
        .spawn((
            Panel,
            Node {
                position_type: PositionType::Absolute,
                right: px(18),
                top: px(68),
                width: px(400),
                padding: UiRect::all(px(20)),
                row_gap: px(10),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.98, 0.96, 0.91, 0.97)),
        ))
        .with_children(|parent| {
            for (i, (label, action)) in rows.into_iter().enumerate() {
                let mut item = parent.spawn((
                    Node {
                        min_height: px(41),
                        align_items: AlignItems::Center,
                        justify_content: if action.is_some() {
                            JustifyContent::Center
                        } else {
                            JustifyContent::Start
                        },
                        ..default()
                    },
                    BackgroundColor(if action.is_some() {
                        Color::srgb(0.45, 0.32, 0.18)
                    } else {
                        Color::NONE
                    }),
                ));
                if let Some(a) = action {
                    item.insert((a, bevy::ui::DeprecatedInteraction::None));
                }
                item.with_children(|p| {
                    p.spawn((
                        Text::new(label),
                        TextFont {
                            font: font.0.clone().into(),
                            font_size: FontSize::Px(if i == 0 { 24. } else { 16. }),
                            ..default()
                        },
                        TextColor(if action.is_some() {
                            Color::WHITE
                        } else {
                            Color::srgb(0.26, 0.17, 0.09)
                        }),
                    ));
                });
            }
        });
}
