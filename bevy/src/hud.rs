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
pub struct Face(pub Handle<Font>);
#[derive(Component)]
pub struct Status;
pub fn setup(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let font = fonts.add(Font::from_bytes(std::fs::read("data/font.otf").unwrap()));
    crate::guide::setup(&mut commands, &font);
    commands.spawn((
        Info,
        Text::new(""),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(18.),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(18),
            top: px(68),
            padding: UiRect::all(px(18)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.05, 0.03, 0.88)),
        Visibility::Hidden,
    ));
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
    pad: Res<crate::touch::Pad>,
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
        State::Arrived => "到着　操作盤でゲートを開けてください",
    };
    let target = match t.button(&w) {
        "gate_open" => "ゲート開",
        "gate_close" => "ゲート閉",
        "dispatch" => "発車",
        "signal" => "シグナル",
        _ => "",
    };
    let mut hint = message.to_owned();
    if d.phase == Phase::Open {
        hint = match d.mode {
            Boarding::Guide => format!(
                "待ち列 {}人　案内済 {}/{}　{}",
                d.waiting(),
                d.staged(),
                d.capacity(),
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
                "E バー確認 {}/{}　{}",
                d.checked.iter().filter(|v| **v).count(),
                d.capacity(),
                if d.bar_aim(&w).is_some() {
                    "確認可能"
                } else {
                    ""
                }
            ),
            Boarding::Signal => "操作盤でシグナル".into(),
            Boarding::Dispatch => "シグナル済み　発車".into(),
            Boarding::Moving => {
                if r.fault > 0. && r.distance > 5. {
                    "安全バーのロック未確認で一時停止".into()
                } else {
                    message.into()
                }
            }
            Boarding::Exit => "降車中".into(),
        };
        if d.loose.is_some_and(|s| d.checked[s]) {
            hint.push_str("　ロック未確認 もう一度 E");
        }
    } else if d.phase != Phase::Before {
        hint.clear();
    }
    let minutes = clock(&d);
    let (month, date) = crate::light::date(d.number);
    let value = format!(
        "{month}月{date}日 {}　{}日目　{:02}:{:02}　{} コイン　評判 Lv{}　｜　{}　{}",
        ["晴れ", "曇り", "雨"][d.office.weather],
        d.number,
        minutes / 60,
        minutes % 60,
        d.coins,
        d.level(),
        hint,
        target
    );
    let value = if pad.enabled {
        value.replace("　｜　", "\n")
    } else {
        value
    };
    if label.0 != value {
        label.0 = value;
    }
}
#[derive(Component)]
pub struct Panel;
#[derive(Component, Clone, Copy)]
pub enum Action {
    Sound(crate::sound::Op),
    Skip,
    Decor(crate::decor::Op),
    Brush(usize),
    Radius(i32),
    TempleFare(i32),
    TempleGoods(i32),
    TemplePhoto(i32),
    TempleItem,
    RemoveTemple,

    Edit(crate::editor::Edit),
    Test,
    TempleCourse(usize),
    Course(usize),
    Extra,
    Second,
    Enter,
    Fare(i32),
    Guide(usize),
    Cancel,
    Priority,
    Page(usize),
    Buy(usize),
    Hire(usize),
    Rotate(usize),
    Fire(usize),
    Item,
    Goods(i32),
    Photo(i32),
    Complaint(usize),
}
pub fn click(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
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
        mouse.clear_just_pressed(MouseButton::Left);
        match *a {
            Action::Sound(op) => d.office.sound.act(op),
            Action::Skip => d.office.tutorial_done = true,
            Action::Decor(op) => d.decor_op(op),
            Action::Brush(i) => d.office.tools.tool = i,
            Action::Radius(i) => d.office.tools.radius = (d.office.tools.radius + i).clamp(2, 9),
            Action::TempleFare(v) => {
                d.office.temple_price = (d.office.temple_price + v).clamp(10, 300)
            }
            Action::TempleGoods(v) => {
                d.office.temple_goods = (d.office.temple_goods + v).clamp(5, 150)
            }
            Action::TemplePhoto(v) => {
                d.office.temple_photo = (d.office.temple_photo + v).clamp(5, 150)
            }
            Action::TempleItem => {
                d.office.temple_item = (d.office.temple_item + 1) % crate::office::ITEMS.len();
                d.office.temple_goods = crate::office::ITEMS[d.office.temple_item].1;
            }
            Action::RemoveTemple => d.remove_temple(),

            Action::Edit(op) => d.edit(op),
            Action::Second => {
                if d.phase == Phase::Management
                    && !d.office.second
                    && d.coins >= crate::second::PRICE
                {
                    d.coins -= crate::second::PRICE;
                    d.office.second = true;
                }
            }
            Action::Extra => d.extend_train(),
            Action::Test => r.dispatch(),
            Action::TempleCourse(level) => d.replace_temple(level),
            Action::Course(level) => d.replace_track(level),
            Action::Enter => d.enter(&mut r),
            Action::Fare(n) => d.fare(n),
            Action::Guide(n) => d.assign(n),
            Action::Cancel => d.selected = None,
            Action::Priority => d.priority = !d.priority,
            Action::Page(i) => d.office.page = i,
            Action::Buy(i) => d.buy(i),
            Action::Hire(i) => d.hire(i),
            Action::Rotate(i) => d.office.rotate(i),
            Action::Fire(i) => {
                d.office.staff.remove(i);
            }
            Action::Item => {
                d.office.item = (d.office.item + 1) % 6;
                d.office.goods = crate::office::ITEMS[d.office.item].1;
            }
            Action::Goods(v) => d.office.goods = (d.office.goods + v).clamp(5, 150),
            Action::Photo(v) => d.office.photo = (d.office.photo + v).clamp(5, 150),
            Action::Complaint(i) => d.resolve(i),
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
    if d.office.sound.open {
        d.office.sound.rows(&mut rows);
    } else if let Some(e) = &d.editor {
        rows = e.rows(d.coins, d.level());
    } else if let Some(id) = d.selected {
        rows.push(("グループ案内".into(), None));
        rows.push((
            format!(
                "{}人を何号車に案内しますか？",
                d.people.iter().filter(|g| g.group == id).count()
            ),
            None,
        ));
        for i in 0..d.capacity() / 2 {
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
                if d.office.temple.is_some() {
                    rows.push((
                        format!("神殿トロッコ　{} コイン", d.office.temple_price),
                        None,
                    ));
                    for v in [-5, 5] {
                        rows.push((format!("{v:+}"), Some(Action::TempleFare(v))))
                    }
                }
                if !r.done {
                    rows.push(("テスト走行する　T".into(), Some(Action::Test)));
                }
                rows.push((
                    if r.done && d.office.temple.is_some() && !d.temple_ready {
                        "神殿トロッコ　試走中"
                    } else if r.done {
                        "開園する　Enter"
                    } else {
                        "開園する（テスト走行が先です）"
                    }
                    .into(),
                    (r.done && (d.office.temple.is_none() || d.temple_ready))
                        .then_some(Action::Enter),
                ));
                rows.push((
                    "音量設定".into(),
                    Some(Action::Sound(crate::sound::Op::Toggle)),
                ));
            }
            Phase::Summary => {
                rows.push((format!("{}日目　閉園", d.number), None));
                rows.push((
                    format!("来客 {} 人　乗車 {} 人", d.visitors(), d.riders),
                    None,
                ));
                rows.push((format!("本日の収入　{} コイン", d.income), None));
                rows.push(("管理へ進む　Enter".into(), Some(Action::Enter)));
            }
            Phase::Management => {
                use crate::office::{ITEMS, LABELS, POSTS};
                match d.office.page {
                    10 => d.office.tools.rows(&mut rows),
                    11..=15 => d.decor_rows(&mut rows),
                    0 => {
                        fare();
                        rows.insert(0, ("閉園後　管理".into(), None));
                        rows.push((
                            format!("優先パス　{}", if d.priority { "販売中" } else { "停止中" }),
                            Some(Action::Priority),
                        ));
                        for (i, label) in ["強化", "スタッフ", "物販", "統計"].iter().enumerate()
                        {
                            rows.push((label.to_string(), Some(Action::Page(i + 1))));
                        }
                        rows.push((
                            "音量設定".into(),
                            Some(Action::Sound(crate::sound::Op::Toggle)),
                        ));
                        rows.push(("装飾".into(), Some(Action::Page(11))));
                        rows.push(("地形編集".into(), Some(Action::Page(10))));
                        rows.push(("コースター".into(), Some(Action::Page(6))));
                        if d.office.temple.is_some() {
                            rows.push((
                                "神殿トロッコ　料金・物販・撤去".into(),
                                Some(Action::Page(7)),
                            ))
                        }
                        rows.push(("次の日へ　Enter".into(), Some(Action::Enter)));
                    }
                    1 => {
                        rows.push(("設備・スタッフ強化".into(), None));
                        for (i, name) in LABELS.iter().enumerate() {
                            let price = d.office.cost(i);
                            rows.push((
                                format!(
                                    "{}　{}",
                                    name,
                                    price.map_or("購入済み".into(), |p| format!("{p} コイン"))
                                ),
                                price.filter(|&p| d.coins >= p).map(|_| Action::Buy(i)),
                            ));
                        }
                        let cost = crate::office::EXTRA_COST;
                        rows.push((
                            if d.office.extra {
                                "車両増結　購入済み".into()
                            } else {
                                format!("車両増結　{cost} コイン")
                            },
                            (!d.office.extra && d.coins >= cost).then_some(Action::Extra),
                        ));
                        let price = crate::second::PRICE;
                        rows.push((
                            if d.office.second {
                                "2編成化　購入済み".into()
                            } else {
                                format!("2編成化　{price} コイン")
                            },
                            (!d.office.second && d.coins >= price).then_some(Action::Second),
                        ));
                    }
                    2 => {
                        rows.push((
                            format!(
                                "スタッフ　{} / {}",
                                d.office.staff.len(),
                                (d.level() - 2).max(0)
                            ),
                            None,
                        ));
                        if d.level() < 3 {
                            rows.push(("評判 Lv3 で雇用できます".into(), None));
                        }
                        for (i, person) in d.office.staff.iter().enumerate() {
                            rows.push((
                                format!("{}　{}　配置を変更", person.name, POSTS[person.post]),
                                Some(Action::Rotate(i)),
                            ));
                        }
                        rows.push(("雇用・解雇".into(), Some(Action::Page(5))));
                    }
                    3 => {
                        rows.push(("出口ショップ".into(), None));
                        rows.push((
                            format!("グッズ　{}", ITEMS[d.office.item].0),
                            Some(Action::Item),
                        ));
                        rows.push((format!("グッズ　{} コイン", d.office.goods), None));
                        for delta in [-5, 5] {
                            rows.push((format!("{delta:+}"), Some(Action::Goods(delta))));
                        }
                        rows.push((format!("ライド写真　{} コイン", d.office.photo), None));
                        for delta in [-5, 5] {
                            rows.push((format!("{delta:+}"), Some(Action::Photo(delta))));
                        }
                    }
                    4 => {
                        rows.push(("統計　直近の営業日".into(), None));
                        for [n, v, r, total] in d.office.history.iter().rev().take(8) {
                            rows.push((format!("{n}日目　来客 {v}　乗車 {r}　収支 {total}"), None));
                        }
                    }
                    7 => {
                        rows.push(("神殿トロッコ".into(), None));
                        rows.push((format!("乗車料金　{} コイン", d.office.temple_price), None));
                        for v in [-5, 5] {
                            rows.push((format!("{v:+}"), Some(Action::TempleFare(v))))
                        }
                        rows.push((
                            format!("グッズ変更　{}", ITEMS[d.office.temple_item].0),
                            Some(Action::TempleItem),
                        ));
                        rows.push((format!("グッズ　{} コイン", d.office.temple_goods), None));
                        for v in [-5, 5] {
                            rows.push((format!("{v:+}"), Some(Action::TempleGoods(v))))
                        }
                        rows.push((format!("写真　{} コイン", d.office.temple_photo), None));
                        for v in [-5, 5] {
                            rows.push((format!("{v:+}"), Some(Action::TemplePhoto(v))))
                        }
                        rows.push(("2台目を撤去".into(), Some(Action::Page(8))));
                    }
                    8 => {
                        rows.push(("神殿トロッコを撤去しますか？".into(), None));
                        rows.push((
                            format!("撤去　+{} コイン", d.office.temple_cost / 2),
                            Some(Action::RemoveTemple),
                        ));
                        rows.push(("キャンセル".into(), Some(Action::Page(7))));
                    }
                    9 => {
                        rows.push(("2台目　既製コース　下取り 50%".into(), None));
                        for level in 1..=5 {
                            let cost = d.temple_quote(level);
                            let (text, action) = if d.office.temple_prefab == level {
                                ("選択中".into(), None)
                            } else if level as i32 > d.level() {
                                (format!("評判 Lv{level} で解放"), None)
                            } else {
                                (
                                    format!("{cost} コイン"),
                                    (d.coins >= cost).then_some(Action::TempleCourse(level)),
                                )
                            };
                            rows.push((format!("Lv{level}　{text}"), action));
                        }
                        rows.push(("コースターに戻る".into(), Some(Action::Page(6))));
                    }
                    6 => {
                        rows.push(("既製コース　下取り 50%".into(), None));
                        rows.push((
                            "自作コース編集　評判 Lv6".into(),
                            (d.level() >= 6).then_some(Action::Edit(crate::editor::Edit::Open)),
                        ));
                        let minimum = crate::temple::initial_price();
                        let (caption, enabled) = if d.office.temple.is_some() {
                            ("2台目　自作コース編集".into(), true)
                        } else if !d.temple_allowed() {
                            ("2台目　評判 Lv6・1台目の完全自動化が必要".into(), false)
                        } else {
                            (format!("2台目を建設　{minimum} コイン"), d.coins >= minimum)
                        };
                        rows.push((
                            caption,
                            enabled.then_some(Action::Edit(crate::editor::Edit::Temple)),
                        ));
                        if d.office.temple.is_some() {
                            rows.push(("2台目　既製コース".into(), Some(Action::Page(9))));
                        }
                        for level in 1..=5 {
                            let cost = d.quote(level);
                            let (text, action) =
                                if level == d.office.prefab && d.office.custom.is_none() {
                                    ("選択中".into(), None)
                                } else if level as i32 > d.level() {
                                    (format!("評判 Lv{level} で解放"), None)
                                } else {
                                    (
                                        format!("{cost} コイン"),
                                        (d.coins >= cost).then_some(Action::Course(level)),
                                    )
                                };
                            rows.push((format!("Lv{level}　{text}"), action));
                        }
                    }
                    5 => {
                        rows.push(("雇用・解雇".into(), None));
                        if d.office.staff.len() < (d.level() - 2).max(0) as usize {
                            for (i, c) in d.office.candidates.iter().enumerate() {
                                rows.push((
                                    format!("雇用　{}　★{}　日給 {}", c.name, c.stars, c.wage()),
                                    Some(Action::Hire(i)),
                                ));
                            }
                        }
                        for (i, c) in d.office.staff.iter().enumerate() {
                            rows.push((
                                format!("解雇　{}　日給 {}", c.name, c.wage()),
                                Some(Action::Fire(i)),
                            ));
                        }
                    }
                    _ => {}
                }
                if d.office.page != 0 {
                    rows.push(("管理に戻る".into(), Some(Action::Page(0))));
                }
            }
            Phase::Open if d.office.complaint > 0. => {
                rows.push(("クレーム対応".into(), None));
                rows.push((
                    if d.waiting() >= 8 {
                        "待ち時間が長くて疲れちゃった…"
                    } else {
                        "案内が分かりにくくて迷っちゃった"
                    }
                    .into(),
                    None,
                ));
                for (i, name) in ["1　謝罪", "2　返金して謝罪", "3　説明"].iter().enumerate()
                {
                    rows.push((name.to_string(), Some(Action::Complaint(i))));
                }
            }
            _ => {}
        }
    }
    let mut key = rows
        .iter()
        .map(|(s, _)| s.as_str())
        .collect::<Vec<_>>()
        .join("|");
    if d.office.page == 10 {
        key.push_str(&d.office.tools.tool.to_string());
    }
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
                row_gap: px(
                    if d.editor.is_some() || d.office.page >= 10 || d.phase == Phase::Management {
                        4
                    } else {
                        6
                    },
                ),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.98, 0.96, 0.91, 0.97)),
        ))
        .with_children(|parent| {
            for (i, (label, action)) in rows.into_iter().enumerate() {
                let mut item = parent.spawn((
                    Node {
                        min_height: px(
                            if d.editor.is_some()
                                || d.office.page >= 10
                                || d.phase == Phase::Management
                            {
                                34
                            } else {
                                37
                            },
                        ),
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

#[derive(Component)]
pub struct Info;

fn clock(d: &Day) -> usize {
    if d.phase == Phase::Before {
        510
    } else {
        540 + (crate::light::fraction(d) * 480.) as usize
    }
}
pub fn info(
    pad: Res<crate::touch::Pad>,
    d: Res<Day>,
    keys: Res<ButtonInput<KeyCode>>,
    mut ui: Single<(&mut Text, &mut Visibility), With<Info>>,
    mut open: Local<bool>,
) {
    if pad.info
        || keys.just_pressed(KeyCode::Tab)
        || keys.just_pressed(KeyCode::KeyI)
        || (ui.0.0.is_empty()
            && std::env::var_os("COASTER_SHOT").is_some()
            && std::env::var_os("CHECK_INFO").is_some())
    {
        *open = !*open;
        *ui.1 = if *open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !*open {
        return;
    }
    let (m, date) = crate::light::date(d.number);
    let season = match m {
        3..=5 => "春",
        6..=8 => "夏",
        9..=11 => "秋",
        _ => "冬",
    };
    let weather = ["晴れ", "曇り", "雨"][d.office.weather];
    let mins = clock(&d);
    let phase = match d.phase {
        Phase::Before => "開園前",
        Phase::Open if d.elapsed >= 360. => "閉園間近",
        Phase::Open => "営業中",
        Phase::Summary => "閉園",
        Phase::Management => "管理",
    };
    let ratio = d.price as f32 / d.standard() as f32;
    let price = if ratio < 0.85 {
        "安め"
    } else if ratio > 1.15 {
        "高め"
    } else {
        "標準"
    };
    let temple = if d.office.temple.is_some() {
        format!(
            "\n神殿トロッコ　料金 {}　待ち {}人\n台の評判 {} pt　乗車 {}人",
            d.office.temple_price,
            d.annex.as_ref().map_or(0, |a| a.waiting()),
            d.office.temple_rep as i32,
            d.annex.as_ref().map_or(0, |a| a.riders)
        )
    } else {
        String::new()
    };
    let value = format!(
        "{}日目　{m}月{date}日　{:02}:{:02}　{phase}\nコイン {}　評判 Lv{}（{} pt）\n{weather}（{season}）　スタッフ {}人\n遺跡探検トロッコ　料金 {}（{price}）\n待ち {}人　台の評判 {} pt{temple}\n\nTab / I で閉じる。園内は歩いて回れます",
        d.number,
        mins / 60,
        mins % 60,
        d.coins,
        d.level(),
        d.rep as i32,
        d.office.staff.len(),
        d.price,
        d.waiting(),
        d.office.coaster_rep as i32
    );
    if ui.0.0 != value {
        ui.0.0 = value
    }
}
