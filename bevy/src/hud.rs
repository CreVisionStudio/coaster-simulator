use crate::day::{Boarding, Day, Phase};
use crate::locale::text as tr;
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
#[derive(Component)]
pub struct Fps;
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
        BackgroundColor(Color::srgba(0.035, 0.095, 0.13, 0.98)),
        Visibility::Hidden,
    ));
    commands.spawn((
        Fps,
        Text::new(""),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(16.),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(10),
            bottom: px(10),
            padding: UiRect::axes(px(10), px(4)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.035, 0.095, 0.13, 0.9)),
        Visibility::Hidden,
    ));
    commands.insert_resource(Face(font.clone()));
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: px(12),
            width: percent(100.),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                Status,
                TextLayout::justify(Justify::Center),
                Text::new(""),
                TextFont {
                    font: font.into(),
                    font_size: FontSize::Px(18.),
                    ..default()
                },
                Node {
                    padding: UiRect::axes(px(16), px(7)),
                    border_radius: BorderRadius::all(px(10)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.035, 0.095, 0.13, 0.94)),
            ));
        });
    // Align with the camera ray even when the window changes aspect or DPI.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(50.),
                top: percent(50.),
                margin: UiRect::all(px(-12)),
                width: px(24),
                height: px(24),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.035, 0.095, 0.13, 0.62)),
        ))
        .with_children(|parent| {
            // Leave a four-pixel gap so the exact point remains visible.
            for (x, y, w, h) in [(4, 11, 6, 2), (14, 11, 6, 2), (11, 4, 2, 6), (11, 14, 2, 6)] {
                parent.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(x),
                        top: px(y),
                        width: px(w),
                        height: px(h),
                        ..default()
                    },
                    BackgroundColor(Color::WHITE),
                ));
            }
        });
}
pub fn status(
    save: Res<crate::office::SaveStatus>,
    pad: Res<crate::touch::Pad>,
    d: Res<Day>,
    t: Res<Track>,
    r: Res<Ride>,
    w: Res<Walker>,
    mut label: Single<&mut Text, With<Status>>,
) {
    let en = d.office.sound.english;
    let message = match r.state {
        State::Waiting if r.done => tr(en, "試走完了"),
        State::Waiting => tr(en, "開園前　 T  テスト走行"),
        State::Running if r.stopped => tr(en, "停止中　Space 連打で再開"),
        State::Running if r.pedal => tr(en, "巻き上げ中　Space 連打"),
        State::Running => tr(en, "走行中　 C  先頭車両視点"),
        State::Arrived => tr(en, "到着　操作盤でゲートを開けてください"),
    };
    let target = match t.button(&w) {
        name if name != crate::console::available(&d, &r) => "",
        "gate_open" => tr(en, "ゲート開"),
        "gate_close" => tr(en, "ゲート閉"),
        "dispatch" => tr(en, "発車"),
        "signal" => tr(en, "シグナル"),
        _ => "",
    };
    let mut hint = message.to_owned();
    if d.phase == Phase::Open {
        hint = match d.mode {
            Boarding::Guide => local_fmt!(
                en,
                "待ち列 {}人　案内済 {}/{}　{}",
                "Queue {}   Guided {}/{}   {}",
                d.waiting(),
                d.staged(),
                d.capacity(),
                if d.aim(&w).is_some() {
                    tr(en, "E 案内")
                } else if d.staged() > 0 {
                    tr(en, "ゲートを開ける")
                } else {
                    tr(en, "待ち列のグループに照準を合わせて E")
                }
            ),
            Boarding::Boarding => tr(en, "乗車中").into(),
            Boarding::Close => tr(en, "全員乗車　ゲートを閉める").into(),
            Boarding::Check => local_fmt!(
                en,
                "E バー確認 {}/{}　{}",
                "E  Check bars {}/{}   {}",
                d.checked.iter().filter(|v| **v).count(),
                d.capacity(),
                if d.bar_aim(&w).is_some() {
                    tr(en, "確認可能")
                } else {
                    ""
                }
            ),
            Boarding::Signal => tr(en, "操作盤でシグナル").into(),
            Boarding::Dispatch => tr(en, "シグナル済み　発車").into(),
            Boarding::Moving => {
                if r.fault > 0. && r.distance > 5. {
                    tr(en, "安全バーのロック未確認で一時停止").into()
                } else {
                    message.into()
                }
            }
            Boarding::Exit => tr(en, "降車中").into(),
        };
        if d.loose.is_some_and(|s| d.checked[s]) {
            hint.push_str(tr(en, "　ロック未確認 もう一度 E"));
        }
    } else if d.phase != Phase::Before {
        hint.clear();
    }
    let minutes = clock(&d);
    let (month, date) = crate::light::date(d.number);
    let value = local_fmt!(
        en,
        "{month}月{date}日 {}　{}日目　{:02}:{:02}　{} コイン　評判 Lv{}　｜　{}　{}",
        "{month}/{date} {}  Day {}  {:02}:{:02}   {} coins   Rep Lv{}　｜　{}   {}",
        [tr(en, "晴れ"), tr(en, "曇り"), tr(en, "雨")][d.office.weather],
        d.number,
        minutes / 60,
        minutes % 60,
        d.coins,
        d.level(),
        hint,
        target
    );
    // Keep the queue action on the same line as its key. Group long
    // operation hints below the calendar instead of wrapping mid-sentence.
    let value = if hint.is_empty() && target.is_empty() {
        value.split_once("　｜　").map_or(value.clone(), |(summary, _)| summary.to_owned())
    } else if pad.enabled || d.phase == Phase::Open {
        value.trim_end().replace("　｜　", "\n")
    } else {
        value
    };
    use crate::office::SaveStatus;
    let value = match *save {
        SaveStatus::Normal => value,
        SaveStatus::Recovered => format!("{value}\n{}",if en {"Recovered the previous save."} else {"前回のバックアップから再開しました"}),
        SaveStatus::ReadOnly => format!("{value}\n{}",if en {"Save unreadable. Progress will not be saved."} else {"セーブを開けません。このプレイは保存されません"}),
        SaveStatus::Busy => format!("{value}\n{}", if en {
            "Game already running. This session will not save."
        } else {
            "ゲームがすでに起動しています。このプレイは保存されません"
        }),
        SaveStatus::Failed => format!("{value}\n{}",if en {"Save failed. Retrying in management."} else {"保存できませんでした。管理画面で再試行します"}),
    };
    if label.0 != value {
        label.0 = value;
    }
}
/// Debug FPS readout (settings toggle, default off). Counts frames and
/// refreshes the label about 4x/sec so text shaping stays negligible;
/// the quality tier is shown alongside for on-device verification.
pub fn fps(
    time: Res<Time>,
    d: Res<Day>,
    quality: Res<crate::render::Quality>,
    mut label: Single<(&mut Text, &mut Visibility), With<Fps>>,
    mut acc: Local<(u32, f32)>,
) {
    if !d.office.sound.show_fps {
        if *label.1 != Visibility::Hidden {
            *label.1 = Visibility::Hidden;
        }
        *acc = (0, 0.);
        return;
    }
    if *label.1 != Visibility::Inherited {
        *label.1 = Visibility::Inherited;
    }
    acc.0 += 1;
    acc.1 += time.delta_secs();
    if acc.1 >= 0.25 {
        let value = format!(
            "{:.0} fps  {}",
            acc.0 as f32 / acc.1,
            quality.tier().label()
        );
        if label.0 .0 != value {
            label.0 .0 = value;
        }
        *acc = (0, 0.);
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
fn shortcut(label: &str, action: Option<Action>) -> (&str, Option<&str>) {
    let key = match action {
        Some(Action::Test) => "T",
        Some(Action::Enter) => "Enter",
        Some(Action::Sound(crate::sound::Op::Mute)) => "M",
        _ => return (label, None),
    };
    if let Some(title) = label.strip_suffix(key)
        && title.ends_with(char::is_whitespace)
    {
        return (title.trim_end(), Some(key));
    }
    (label, None)
}

#[test]
fn shortcut_labels_preserve_translations_and_other_actions() {
    for en in [false, true] {
        let label = tr(en, "テスト走行する　T");
        assert_eq!(shortcut(label, Some(Action::Test)).1, Some("T"));
        let label = tr(en, "開園する　Enter");
        assert_eq!(shortcut(label, Some(Action::Enter)).1, Some("Enter"));
        assert_eq!(shortcut(label, None), (label, None));
    }
}

fn paired_control(action: &Action) -> bool {
    matches!(action, Action::Fare(_) | Action::TempleFare(_) | Action::Sound(crate::sound::Op::Volume(_)))
}

#[test]
fn sound_menu_groups_volume_and_preserves_mute_shortcut() {
    for english in [false, true] {
        let mut settings = crate::sound::Settings::default();
        settings.english = english;
        let mut rows = Vec::new();
        settings.rows(&mut rows);
        assert!(rows[0].1.is_none());
        assert_eq!(rows.iter().filter(|(_, a)| a.as_ref().is_some_and(paired_control)).count(), 2);
        assert!(rows.iter().any(|(label, a)| shortcut(label, *a).1 == Some("M")));
    }
}

pub fn button_color(action: &Action, state: bevy::ui::DeprecatedInteraction) -> Color {
    use bevy::ui::DeprecatedInteraction::*;
    let base = match action {
        Action::Test | Action::Enter => [0.02, 0.39, 0.33],
        a if paired_control(a) => [0.77, 0.87, 0.85],
        Action::Skip => [0.19, 0.31, 0.36],
        _ => [0.10, 0.21, 0.26],
    };
    let offset = match state {
        Pressed => -0.06,
        Hovered => 0.10,
        None => 0.,
    };
    let [r, g, b] = base.map(|c: f32| (c + offset).max(0.));
    Color::srgb(r, g, b)
}

pub fn click(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut d: ResMut<Day>,
    mut r: ResMut<Ride>,
    mut items: Query<
        (&Action, &bevy::ui::DeprecatedInteraction, Option<&mut BackgroundColor>),
        Changed<bevy::ui::DeprecatedInteraction>,
    >,
) {
    for (a, state, color) in &mut items {
        if let Some(mut color) = color {
            color.0 = button_color(a, *state);
        }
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
// Keep horizontal dimensions and text sizes stable while tightening tall menus.
fn menu_spacing(height: f32, lines: usize, compact: bool) -> (i32, i32, i32) {
    let (gap, row) = if compact { (4, 34) } else { (6, 37) };
    let available = height.floor() as i32 - 68 - 12 - 4;
    let body = lines.saturating_sub(1) as i32;
    if body == 0 || 40 + 38 + body * (gap + row) <= available {
        return (20, gap, row);
    }
    (10, 3, ((available - 20 - 38) / body - 3).clamp(23, row))
}

// Wrapped translations and very small logical viewports may still overflow.
// Scale the whole button hierarchy about the top-right corner, including hit tests.
pub fn fit_menu(
    window: Single<&Window>,
    guide: Single<&Visibility, With<crate::guide::Card>>,
    mut panels: Query<(&ComputedNode, &mut UiTransform), With<Panel>>,
) {
    for (node, mut transform) in &mut panels {
        let size = node.size() * node.inverse_scale_factor();
        if size.min_element() <= 0. {
            continue;
        }
        // Reserve the tutorial's left margin, width and a 10px gutter.
        let available = if **guide == Visibility::Visible {
            window.width() - 48. - (window.width() * 0.44).min(408.)
        } else {
            window.width() - 36.
        };
        let scale = ((window.height() - 80.) / size.y)
            .min(available / size.x)
            .clamp(0.01, 1.);
        let offset = (1. - scale) * 50.;
        transform.set_if_neq(UiTransform {
            scale: Vec2::splat(scale),
            translation: Val2::percent(offset, -offset),
            ..default()
        });
    }
}

#[test]
fn editor_menu_preserves_normal_spacing_and_fits_short_windows() {
    assert_eq!(menu_spacing(720., 14, true), (20, 4, 34));
    assert_eq!(menu_spacing(540., 7, false), (20, 6, 37));
    for height in [480, 540, 600] {
        let (pad, gap, row) = menu_spacing(height as f32, 14, true);
        assert!(68 + 4 + 2 * pad + 38 + 13 * (gap + row) <= height - 12);
    }
}

fn opening_metric(i: usize, en: bool, visitors: impl std::fmt::Display, fare: impl std::fmt::Display, standard: impl std::fmt::Display) -> Option<(&'static str, String)> {
    match (i, en) {
        (1, false) => Some(("本日の来客見込み", format!("約 {visitors} 人"))),
        (1, true) => Some(("Visitors expected", format!("About {visitors}"))),
        (2, false) => Some(("乗車料金", format!("{fare} コイン（標準 {standard}）"))),
        (2, true) => Some(("Fare", format!("{fare} coins (standard {standard})"))),
        _ => None,
    }
}

#[test]
fn opening_readings_preserve_prices_and_forecast_in_both_languages() {
    for en in [false, true] {
        assert!(opening_metric(1, en, 42, 35, 30).unwrap().1.contains("42"));
        let fare = opening_metric(2, en, 42, 35, 30).unwrap().1;
        assert!(fare.contains("35") && fare.contains("30"));
        assert!(opening_metric(3, en, 42, 35, 30).is_none());
    }
}

pub fn menu(
    window: Single<&Window>,
    mut commands: Commands,
    mut cursor: Single<&mut CursorOptions>,
    d: Res<Day>,
    r: Res<Ride>,
    font: Res<Face>,
    old: Query<Entity, With<Panel>>,
    mut previous: Local<String>,
) {
    let en = d.office.sound.english;
    let mut rows: Vec<(String, Option<Action>)> = vec![];
    let mut opening = false;
    let mut fare = || {
        rows.push((
            local_fmt!(
                en,
                "乗車料金　{} コイン　（標準 {}）",
                "Fare  {} coins  (standard {})",
                d.price,
                d.standard()
            ),
            None,
        ));
        rows.push(("− 5".into(), Some(Action::Fare(-5))));
        rows.push(("＋ 5".into(), Some(Action::Fare(5))));
    };
    if d.office.sound.open {
        d.office.sound.rows(&mut rows);
    } else if let Some(e) = &d.editor {
        rows = e.rows(en, d.coins, d.level());
    } else if let Some(id) = d.selected {
        rows.push((tr(en, "グループ案内").into(), None));
        rows.push((
            local_fmt!(
                en,
                "{}人を何号車に案内しますか？",
                "Which car for {} guests?",
                d.people.iter().filter(|g| g.group == id).count()
            ),
            None,
        ));
        for i in 0..d.capacity() / 2 {
            rows.push((
                local_fmt!(en, "{} 号車", "Car {}", i + 1),
                Some(Action::Guide(i)),
            ));
        }
        rows.push((tr(en, "やめる").into(), Some(Action::Cancel)));
    } else {
        match d.phase {
            Phase::Before if r.state == State::Waiting => {
                opening = true;
                fare();
                rows.insert(
                    0,
                    (
                        local_fmt!(en, "{}日目　開園前", "Day {}   Before opening", d.number),
                        None,
                    ),
                );
                rows.insert(
                    1,
                    (
                        local_fmt!(
                            en,
                            "本日の来客見込み　約 {} 人",
                            "About {} visitors expected",
                            d.expected()
                        ),
                        None,
                    ),
                );
                if d.office.temple.is_some() {
                    rows.push((
                        local_fmt!(
                            en,
                            "神殿トロッコ　{} コイン",
                            "Temple Cart   {} coins",
                            d.office.temple_price
                        ),
                        None,
                    ));
                    for v in [-5, 5] {
                        rows.push((format!("{v:+}"), Some(Action::TempleFare(v))))
                    }
                }
                if !r.done {
                    rows.push((tr(en, "テスト走行する　T").into(), Some(Action::Test)));
                }
                rows.push((
                    if r.done && d.office.temple.is_some() && !d.temple_ready {
                        tr(en, "神殿トロッコ　試走中")
                    } else if r.done {
                        tr(en, "開園する　Enter")
                    } else {
                        tr(en, "開園する（テスト走行が先です）")
                    }
                    .into(),
                    (r.done && (d.office.temple.is_none() || d.temple_ready))
                        .then_some(Action::Enter),
                ));
                rows.push((
                    tr(en, "音量・言語設定").into(),
                    Some(Action::Sound(crate::sound::Op::Toggle)),
                ));
            }
            Phase::Summary => {
                rows.push((
                    local_fmt!(en, "{}日目　閉園", "Day {}   Closed", d.number),
                    None,
                ));
                rows.push((
                    local_fmt!(
                        en,
                        "来客 {} 人　乗車 {} 人",
                        "Visitors {}   Riders {}",
                        d.visitors(),
                        d.riders
                    ),
                    None,
                ));
                rows.push((
                    local_fmt!(
                        en,
                        "本日の収入　{} コイン",
                        "Income today   {} coins",
                        d.income
                    ),
                    None,
                ));
                rows.push((tr(en, "管理へ進む　Enter").into(), Some(Action::Enter)));
            }
            Phase::Management => {
                use crate::office::{ITEMS, LABELS, POSTS};
                match d.office.page {
                    10 => d.office.tools.rows(en, &mut rows),
                    11..=15 => d.decor_rows(&mut rows),
                    0 => {
                        fare();
                        rows.insert(0, (tr(en, "閉園後　管理").into(), None));
                        rows.push((
                            local_fmt!(
                                en,
                                "優先パス　{}",
                                "Fast pass   {}",
                                if d.priority {
                                    tr(en, "販売中")
                                } else {
                                    tr(en, "停止中")
                                }
                            ),
                            Some(Action::Priority),
                        ));
                        for (i, label) in [
                            tr(en, "強化"),
                            tr(en, "スタッフ"),
                            tr(en, "物販"),
                            tr(en, "統計"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            rows.push((label.to_string(), Some(Action::Page(i + 1))));
                        }
                        rows.push((
                            tr(en, "音量・言語設定").into(),
                            Some(Action::Sound(crate::sound::Op::Toggle)),
                        ));
                        rows.push((tr(en, "装飾").into(), Some(Action::Page(11))));
                        rows.push((tr(en, "地形編集").into(), Some(Action::Page(10))));
                        rows.push((tr(en, "コースター").into(), Some(Action::Page(6))));
                        if d.office.temple.is_some() {
                            rows.push((
                                tr(en, "神殿トロッコ　料金・物販・撤去").into(),
                                Some(Action::Page(7)),
                            ))
                        }
                        rows.push((tr(en, "次の日へ　Enter").into(), Some(Action::Enter)));
                    }
                    1 => {
                        rows.push((tr(en, "設備・スタッフ強化").into(), None));
                        for (i, name) in LABELS.iter().enumerate() {
                            let price = d.office.cost(i);
                            rows.push((
                                format!(
                                    "{}　{}",
                                    tr(en, name),
                                    price.map_or(tr(en, "購入済み").into(), |p| local_fmt!(
                                        en,
                                        "{p} コイン",
                                        "{p} coins"
                                    ))
                                ),
                                price.filter(|&p| d.coins >= p).map(|_| Action::Buy(i)),
                            ));
                        }
                        let cost = crate::office::EXTRA_COST;
                        rows.push((
                            if d.office.extra {
                                tr(en, "車両増結　購入済み").into()
                            } else {
                                local_fmt!(
                                    en,
                                    "車両増結　{cost} コイン",
                                    "Extra cars   {cost} coins"
                                )
                            },
                            (!d.office.extra && d.coins >= cost).then_some(Action::Extra),
                        ));
                        let price = crate::second::PRICE;
                        rows.push((
                            if d.office.second {
                                tr(en, "2編成化　購入済み").into()
                            } else {
                                local_fmt!(
                                    en,
                                    "2編成化　{price} コイン",
                                    "Second train   {price} coins"
                                )
                            },
                            (!d.office.second && d.coins >= price).then_some(Action::Second),
                        ));
                    }
                    2 => {
                        rows.push((
                            local_fmt!(
                                en,
                                "スタッフ　{} / {}",
                                "Staff  {} / {}",
                                d.office.staff.len(),
                                (d.level() - 2).max(0)
                            ),
                            None,
                        ));
                        if d.level() < 3 {
                            rows.push((tr(en, "評判 Lv3 で雇用できます").into(), None));
                        }
                        for (i, person) in d.office.staff.iter().enumerate() {
                            rows.push((
                                local_fmt!(
                                    en,
                                    "{}　{}　配置を変更",
                                    "{}  {}  Change post",
                                    person.name,
                                    tr(en, POSTS[person.post])
                                ),
                                Some(Action::Rotate(i)),
                            ));
                        }
                        rows.push((tr(en, "雇用・解雇").into(), Some(Action::Page(5))));
                    }
                    3 => {
                        rows.push((tr(en, "出口ショップ").into(), None));
                        rows.push((
                            local_fmt!(
                                en,
                                "グッズ　{}",
                                "Item   {}",
                                tr(en, ITEMS[d.office.item].0)
                            ),
                            Some(Action::Item),
                        ));
                        rows.push((
                            local_fmt!(en, "グッズ　{} コイン", "Goods   {} coins", d.office.goods),
                            None,
                        ));
                        for delta in [-5, 5] {
                            rows.push((format!("{delta:+}"), Some(Action::Goods(delta))));
                        }
                        rows.push((
                            local_fmt!(
                                en,
                                "ライド写真　{} コイン",
                                "Ride photo   {} coins",
                                d.office.photo
                            ),
                            None,
                        ));
                        for delta in [-5, 5] {
                            rows.push((format!("{delta:+}"), Some(Action::Photo(delta))));
                        }
                    }
                    4 => {
                        rows.push((tr(en, "統計　直近の営業日").into(), None));
                        for [n, v, r, total] in d.office.history.iter().rev().take(8) {
                            rows.push((
                                local_fmt!(
                                    en,
                                    "{n}日目　来客 {v}　乗車 {r}　収支 {total}",
                                    "Day {n}   Guests {v}   Riders {r}   Net {total}"
                                ),
                                None,
                            ));
                        }
                    }
                    7 => {
                        rows.push((tr(en, "神殿トロッコ").into(), None));
                        rows.push((
                            local_fmt!(
                                en,
                                "乗車料金　{} コイン",
                                "Fare   {} coins",
                                d.office.temple_price
                            ),
                            None,
                        ));
                        for v in [-5, 5] {
                            rows.push((format!("{v:+}"), Some(Action::TempleFare(v))))
                        }
                        rows.push((
                            local_fmt!(
                                en,
                                "グッズ変更　{}",
                                "Change item   {}",
                                tr(en, ITEMS[d.office.temple_item].0)
                            ),
                            Some(Action::TempleItem),
                        ));
                        rows.push((
                            local_fmt!(
                                en,
                                "グッズ　{} コイン",
                                "Goods   {} coins",
                                d.office.temple_goods
                            ),
                            None,
                        ));
                        for v in [-5, 5] {
                            rows.push((format!("{v:+}"), Some(Action::TempleGoods(v))))
                        }
                        rows.push((
                            local_fmt!(
                                en,
                                "写真　{} コイン",
                                "Photo   {} coins",
                                d.office.temple_photo
                            ),
                            None,
                        ));
                        for v in [-5, 5] {
                            rows.push((format!("{v:+}"), Some(Action::TemplePhoto(v))))
                        }
                        rows.push((tr(en, "2台目を撤去").into(), Some(Action::Page(8))));
                    }
                    8 => {
                        rows.push((tr(en, "神殿トロッコを撤去しますか？").into(), None));
                        rows.push((
                            local_fmt!(
                                en,
                                "撤去　+{} コイン",
                                "Remove for +{} coins",
                                d.office.temple_cost / 2
                            ),
                            Some(Action::RemoveTemple),
                        ));
                        rows.push((tr(en, "キャンセル").into(), Some(Action::Page(7))));
                    }
                    9 => {
                        rows.push((tr(en, "2台目　既製コース　下取り 50%").into(), None));
                        for level in 1..=5 {
                            let cost = d.temple_quote(level);
                            let (text, action) = if d.office.temple_prefab == level {
                                (tr(en, "選択中").into(), None)
                            } else if level as i32 > d.level() {
                                (
                                    local_fmt!(
                                        en,
                                        "評判 Lv{level} で解放",
                                        "Unlock at rep Lv{level}"
                                    ),
                                    None,
                                )
                            } else {
                                (
                                    local_fmt!(en, "{cost} コイン", "{cost} coins"),
                                    (d.coins >= cost).then_some(Action::TempleCourse(level)),
                                )
                            };
                            rows.push((format!("Lv{level}　{text}"), action));
                        }
                        rows.push((tr(en, "コースターに戻る").into(), Some(Action::Page(6))));
                    }
                    6 => {
                        rows.push((tr(en, "既製コース　下取り 50%").into(), None));
                        rows.push((
                            tr(en, "自作コース編集　評判 Lv6").into(),
                            (d.level() >= 6).then_some(Action::Edit(crate::editor::Edit::Open)),
                        ));
                        let minimum = crate::temple::initial_price();
                        let (caption, enabled) = if d.office.temple.is_some() {
                            (tr(en, "2台目　自作コース編集").into(), true)
                        } else if !d.temple_allowed() {
                            (
                                tr(en, "2台目　評判 Lv6・1台目の完全自動化が必要").into(),
                                false,
                            )
                        } else {
                            (
                                local_fmt!(
                                    en,
                                    "2台目を建設　{minimum} コイン",
                                    "Build coaster 2   {minimum} coins"
                                ),
                                d.coins >= minimum,
                            )
                        };
                        rows.push((
                            caption,
                            enabled.then_some(Action::Edit(crate::editor::Edit::Temple)),
                        ));
                        if d.office.temple.is_some() {
                            rows.push((tr(en, "2台目　既製コース").into(), Some(Action::Page(9))));
                        }
                        for level in 1..=5 {
                            let cost = d.quote(level);
                            let (text, action) =
                                if level == d.office.prefab && d.office.custom.is_none() {
                                    (tr(en, "選択中").into(), None)
                                } else if level as i32 > d.level() {
                                    (
                                        local_fmt!(
                                            en,
                                            "評判 Lv{level} で解放",
                                            "Unlock at rep Lv{level}"
                                        ),
                                        None,
                                    )
                                } else {
                                    (
                                        local_fmt!(en, "{cost} コイン", "{cost} coins"),
                                        (d.coins >= cost).then_some(Action::Course(level)),
                                    )
                                };
                            rows.push((format!("Lv{level}　{text}"), action));
                        }
                    }
                    5 => {
                        rows.push((tr(en, "雇用・解雇").into(), None));
                        if d.office.staff.len() < (d.level() - 2).max(0) as usize {
                            for (i, c) in d.office.candidates.iter().enumerate() {
                                rows.push((
                                    local_fmt!(
                                        en,
                                        "雇用　{}　★{}　日給 {}",
                                        "Hire {}   ★{}   Daily wage {}",
                                        c.name,
                                        c.stars,
                                        c.wage()
                                    ),
                                    Some(Action::Hire(i)),
                                ));
                            }
                        }
                        for (i, c) in d.office.staff.iter().enumerate() {
                            rows.push((
                                local_fmt!(
                                    en,
                                    "解雇　{}　日給 {}",
                                    "Dismiss {}   Daily wage {}",
                                    c.name,
                                    c.wage()
                                ),
                                Some(Action::Fire(i)),
                            ));
                        }
                    }
                    _ => {}
                }
                if d.office.page != 0 {
                    rows.push((tr(en, "管理に戻る").into(), Some(Action::Page(0))));
                }
            }
            Phase::Open if d.office.complaint > 0. => {
                rows.push((tr(en, "クレーム対応").into(), None));
                rows.push((
                    if d.waiting() >= 8 {
                        tr(en, "待ち時間が長くて疲れちゃった…")
                    } else {
                        tr(en, "案内が分かりにくくて迷っちゃった")
                    }
                    .into(),
                    None,
                ));
                for (i, name) in [
                    tr(en, "1　謝罪"),
                    tr(en, "2　返金して謝罪"),
                    tr(en, "3　説明"),
                ]
                .iter()
                .enumerate()
                {
                    rows.push((name.to_string(), Some(Action::Complaint(i))));
                }
            }
            _ => {}
        }
    }
    // The first two readings share an aligned value column. Keep the
    // original strings in the menu key so a price change invalidates it.
    let half = rows
        .iter()
        .filter(|(_, a)| a.as_ref().is_some_and(paired_control))
        .count();
    let compact = d.editor.is_some() || d.office.page >= 10 || d.phase == Phase::Management;
    let (pad, gap, row) = menu_spacing(window.height(), rows.len() - half / 2, compact);
    let mut key = rows
        .iter()
        .map(|(s, _)| s.as_str())
        .collect::<Vec<_>>()
        .join("|");
    if d.office.page == 10 {
        key.push_str(&d.office.tools.tool.to_string());
    }
    if !rows.is_empty() {
        key.push_str(&format!("|{pad}/{gap}/{row}"));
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
                padding: UiRect::axes(px(20), px(pad)),
                border_radius: BorderRadius::all(px(14)),
                border: UiRect::top(px(4)),
                column_gap: px(6),
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(gap),
                flex_direction: FlexDirection::Row,
                ..default()
            },
            BorderColor::all(Color::srgb(0.91, 0.65, 0.25)),
            BackgroundColor(Color::srgba(0.98, 0.96, 0.91, 0.97)),
        ))
        .with_children(|parent| {
            let line_count = rows.len();
            for (i, (label, action)) in rows.into_iter().enumerate() {
                let (label, key) = shortcut(&label, action);
                let paired = action.as_ref().is_some_and(paired_control);
                let title = i == 0 && action.is_none();
                let metric = if opening {
                    opening_metric(i, en, d.expected(), d.price, d.standard())
                } else {
                    None
                };
                let note = opening && action.is_none() && i > 2 && i + 2 == line_count;
                let mut item = parent.spawn((
                    Node {
                        width: if paired {
                            px(177)
                        } else {
                            percent(100)
                        },
                        border_radius: BorderRadius::all(px(7)),
                        min_height: px(row),
                        padding: if title || metric.is_some() { UiRect::horizontal(px(12)) } else { default() },
                        column_gap: px(12),
                        align_items: AlignItems::Center,
                        justify_content: if metric.is_some() {
                            JustifyContent::SpaceBetween
                        } else if action.is_some() || note {
                            JustifyContent::Center
                        } else {
                            JustifyContent::Start
                        },
                        ..default()
                    },
                    BackgroundColor(if let Some(a) = action {
                        button_color(&a, bevy::ui::DeprecatedInteraction::None)
                    } else if title {
                        Color::srgb(0.045, 0.15, 0.19)
                    } else if metric.is_some() {
                        Color::srgb(0.92, 0.91, 0.85)
                    } else {
                        Color::NONE
                    }),
                ));
                if let Some(a) = action {
                    item.insert((a, bevy::ui::DeprecatedInteraction::None));
                }
                item.with_children(|p| {
                    p.spawn((
                        Text::new(metric.as_ref().map_or(label, |m| m.0)),
                        TextFont {
                            font: font.0.clone().into(),
                            font_size: FontSize::Px(if title { 21. } else if note { 15. } else if paired || key.is_some() { 18. } else { 16. }),
                            ..default()
                        },
                        TextColor(if title || (action.is_some() && !paired) {
                            Color::WHITE
                        } else {
                            Color::srgb(0.07, 0.17, 0.21)
                        }),
                    ));
                    if let Some((_, value)) = metric {
                        p.spawn((
                            Text::new(value),
                            TextFont {
                                font: font.0.clone().into(),
                                font_size: FontSize::Px(17.),
                                ..default()
                            },
                            TextColor(Color::srgb(0.01, 0.31, 0.26)),
                        ));
                    }
                    if let Some(key) = key {
                        p.spawn((
                            Node {
                                padding: UiRect::axes(px(8), px(1)),
                                border_radius: BorderRadius::all(px(5)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.98, 0.91, 0.72)),
                            Text::new(key),
                            TextFont {
                                font: font.0.clone().into(),
                                font_size: FontSize::Px(14.),
                                ..default()
                            },
                            TextColor(Color::srgb(0.07, 0.17, 0.21)),
                        ));
                    }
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
    let en = d.office.sound.english;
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
        3..=5 => tr(en, "春"),
        6..=8 => tr(en, "夏"),
        9..=11 => tr(en, "秋"),
        _ => tr(en, "冬"),
    };
    let weather = [tr(en, "晴れ"), tr(en, "曇り"), tr(en, "雨")][d.office.weather];
    let mins = clock(&d);
    let phase = match d.phase {
        Phase::Before => tr(en, "開園前"),
        Phase::Open if d.elapsed >= 360. => tr(en, "閉園間近"),
        Phase::Open => tr(en, "営業中"),
        Phase::Summary => tr(en, "閉園"),
        Phase::Management => tr(en, "管理"),
    };
    let ratio = d.price as f32 / d.standard() as f32;
    let price = if ratio < 0.85 {
        tr(en, "安め")
    } else if ratio > 1.15 {
        tr(en, "高め")
    } else {
        tr(en, "標準")
    };
    let temple = if d.office.temple.is_some() {
        local_fmt!(
            en,
            "\n神殿トロッコ　料金 {}　待ち {}人\n台の評判 {} pt　乗車 {}人",
            "\nTemple Cart   Fare {}   Queue {}\nRide reputation {} pt   Riders {}",
            d.office.temple_price,
            d.annex.as_ref().map_or(0, |a| a.waiting()),
            d.office.temple_rep as i32,
            d.annex.as_ref().map_or(0, |a| a.riders)
        )
    } else {
        String::new()
    };
    let value = local_fmt!(
        en,
        "{}日目　{m}月{date}日　{:02}:{:02}　{phase}\nコイン {}　評判 Lv{}（{} pt）\n{weather}（{season}）　スタッフ {}人\n遺跡探検トロッコ　料金 {}（{price}）\n待ち {}人　台の評判 {} pt{temple}\n\nTab / I で閉じる。園内は歩いて回れます",
        "Day {}  {m}/{date}  {:02}:{:02}  {phase}\nCoins {}   Rep Lv{} ({} pt)\n{weather} ({season})   Staff {}\nRuins Explorer   Fare {} ({price})\nQueue {}   Ride reputation {} pt{temple}\n\nTab / I to close. You can explore the park.",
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
