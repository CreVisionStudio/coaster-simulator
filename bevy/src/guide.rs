use crate::locale::text as tr;
// First-day guide. The furthest reached step survives later dispatch cycles.
use crate::{
    day::{Boarding, Day, Phase},
    hud::{Action, Info},
    ride::{Ride, State},
};
use bevy::prelude::*;

fn step(d: &Day, r: &Ride) -> usize {
    match d.phase {
        Phase::Before => usize::from(r.done),
        Phase::Summary | Phase::Management => 9,
        Phase::Open => match d.mode {
            Boarding::Guide => 2,
            Boarding::Boarding => 3,
            Boarding::Close => 4,
            Boarding::Check => 5,
            Boarding::Signal | Boarding::Dispatch => 6,
            Boarding::Moving if r.state != State::Arrived => 7,
            _ => 8,
        },
    }
}
fn body(i: usize, d: &Day, r: &Ride) -> String {
    let en = d.office.sound.english;
    match i{
 0 if r.state==State::Arrived=>tr(en,"操作盤でゲートを開けて、テスト走行を完了します。"),
 0 if r.state==State::Running=>tr(en,"坂では Space を連打して巻き上げます。到着後は操作盤でゲートを開けます。"),
 0=>tr(en,"まず T でテスト走行。坂では Space を連打してペダルをこぎます。WASD で移動できます。"),
 1=>tr(en,"Z / X で料金を変更し、Enter で開園します。Tab で園内のデータを確認できます。"),
 2=>tr(en,"待ち列のグループに照準を合わせて E で号車を選びます。案内後、操作盤でゲートを開けます。"),
 3=>tr(en,"乗車中です。全員が座って安全バーを下げるまで待ちます。"),
 4=>tr(en,"全員乗車しました。操作盤でゲートを閉めます。"),
 5=>return local_fmt!(en,"列車の横で各席に近づき E で安全バーを確認。ロックされていない席ではもう一度 E。　{} / {}","Walk alongside the train and press E at each seat. Press E again for an unlocked bar.  {} / {}",d.checked[..d.capacity()].iter().filter(|v|**v).count(),d.capacity()),
 6 if d.loose.is_some()=>tr(en,"ロックされていない席があります。E でもう一度確認してください。"),
 6 if d.mode==Boarding::Dispatch=>tr(en,"シグナル完了。操作盤の発車ボタンを押します。"),
 6=>tr(en,"操作盤でシグナルを出してから発車します。"),
 7 if r.pedal=>tr(en,"坂では Space を連打してペダルをこぎ、上まで巻き上げます。"),
 7=>tr(en,"発車しました。坂では Space を連打します。C で先頭車両の視点に変更できます。"),
 8 if d.mode==Boarding::Moving&&r.state==State::Arrived=>tr(en,"到着しました。操作盤でゲートを開けて降車を案内します。"),
 8 if d.mode==Boarding::Exit=>tr(en,"降車中です。出口ショップのグッズと写真が売上になります。"),
 8=>tr(en,"1回の運行が完了しました。閉園まで同じ流れで運行しましょう。"),
 _ if d.phase==Phase::Summary=>tr(en,"閉園しました。売上や評判を確認し、Enter で管理画面へ進みます。"),
 _=>tr(en,"料金・強化・スタッフ・装飾を管理できます。Enter で次の日へ進みます。"),
 }.into()
}
fn target(i: usize, d: &Day, r: &Ride) -> Option<Vec3> {
    let panel = Vec3::new(8.6, 4.35, 2.6);
    Some(match i {
        // Step 2 is "aim at the queue group": point at the queue
        // head (west stairs), not the panel, or the guests are
        // effectively hidden behind the station from the panel.
        2 => d
            .people
            .iter()
            .find(|g| g.place == crate::day::Place::Waiting)
            .map(|g| g.pos + Vec3::Y * 1.9)
            .unwrap_or(panel),
        0 | 4 | 6 => panel,
        3 => Vec3::new(0., 4.4, 1.2),
        5 => {
            let seat = d.checked[..d.capacity()].iter().position(|v| !*v)?;
            d.bar_pos(seat)
        }
        7 if r.pedal => Vec3::new(10.95, 4.1, 2.6),
        7 => Vec3::new(6., 4.4, 0.),
        8 if d.mode == Boarding::Exit => Vec3::new(0., 4.4, -2.6),
        8 => panel,
        _ => return None,
    })
}
#[derive(Component)]
pub struct Card;
#[derive(Component)]
pub struct Pointer;

#[derive(Component)]
pub struct StepMark(usize);

fn mark_color(index: usize, current: usize) -> Color {
    if index <= current {
        Color::srgb(1., 0.76, 0.36)
    } else {
        Color::srgb(0.24, 0.34, 0.38)
    }
}

#[test]
fn tutorial_marks_include_current_step() {
    for current in 0..10 {
        assert_eq!((0..10).filter(|&i| mark_color(i,current) == mark_color(0,0)).count(), current+1);
    }
}
pub fn setup(cmd: &mut Commands, font: &Handle<Font>) {
    let label = |size| TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    };
    cmd.spawn((
        Card,
        Node {
            position_type: PositionType::Absolute,
            left: px(20),
            bottom: px(24),
            width: px(408),
            max_width: percent(44),
            border_radius: BorderRadius::all(px(14)),
            border: UiRect::left(px(4)),
            padding: UiRect::all(px(16)),
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            ..default()
        },
        BackgroundColor(Color::srgba(0.035, 0.095, 0.13, 0.94)),
        BorderColor::all(Color::srgb(0.91, 0.65, 0.25)),
        Visibility::Hidden,
    ))
    .with_children(|p| {
        p.spawn((Text::new(""), label(16.), TextColor(mark_color(0,0))));
        p.spawn(Node {
            column_gap: px(4),
            ..default()
        }).with_children(|bar| {
            for index in 0..10 {
                bar.spawn((
                    StepMark(index),
                    Node {
                        height: px(4),
                        flex_grow: 1.,
                        border_radius: BorderRadius::all(px(2)),
                        ..default()
                    },
                    BackgroundColor(mark_color(index,0)),
                ));
            }
        });
        p.spawn((Text::new(""), label(17.)));
        p.spawn((
            Action::Skip,
            bevy::ui::DeprecatedInteraction::None,
            Node {
                padding: UiRect::all(px(7)),
                border_radius: BorderRadius::all(px(7)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(crate::hud::button_color(&Action::Skip, bevy::ui::DeprecatedInteraction::None)),
        ))
        .with_children(|b| {
            b.spawn((Text::new(""), label(16.)));
        });
    });
    cmd.spawn((
        Pointer,
        Text::new("●"),
        label(24.),
        TextColor(Color::srgb(1., 0.84, 0.18)),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        Visibility::Hidden,
    ));
}
pub fn update(
    mut d: ResMut<Day>,
    r: Res<Ride>,
    keys: Res<ButtonInput<KeyCode>>,
    mut progress: Local<usize>,
    mut card: Single<(&mut Visibility, &Children), (With<Card>, Without<Pointer>, Without<Info>)>,
    mut pointer: Single<(&mut Visibility, &mut Node), (With<Pointer>, Without<Info>)>,
    info: Single<&Visibility, With<Info>>,
    cam: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    window: Single<&Window>,
    children: Query<&Children>,
    mut text: Query<&mut Text>,
    mut marks: Query<(&StepMark, &mut BackgroundColor)>,
) {
    let en = d.office.sound.english;
    *pointer.0 = Visibility::Hidden;
    if d.number == 1 && keys.just_pressed(KeyCode::KeyY) {
        d.office.tutorial_done = true
    }
    if d.number != 1
        || d.office.tutorial_done
        || d.editor.is_some()
        || d.office.page != 0
        || **info == Visibility::Visible
    {
        *card.0 = Visibility::Hidden;
        return;
    }
    *progress = (*progress).max(step(&d, &r));
    let i = *progress;
    *card.0 = Visibility::Visible;
    let heading = local_fmt!(en, "チュートリアル　{} / 10", "Tutorial  {} / 10", i + 1);
    let message = body(i, &d, &r);
    for (mark, mut color) in &mut marks {
        color.set_if_neq(BackgroundColor(mark_color(mark.0, i)));
    }
    let skip = if i == 9 {
        tr(en, "完了　Y")
    } else {
        tr(en, "スキップ　Y")
    };
    for (e, s) in [
        (card.1[0], heading.as_str()),
        (card.1[2], message.as_str()),
        (children.get(card.1[3]).unwrap()[0], skip),
    ] {
        let mut line = text.get_mut(e).unwrap();
        if line.0 != s {
            line.0 = s.to_owned()
        }
    }
    if let Some(p) = target(i, &d, &r)
        && let Some(pos) = crate::render::world_to_window(cam.0, cam.1, p, window.size())
    {
        pointer.1.left = px(pos.x - 12.);
        pointer.1.top = px(pos.y - 26.);
        *pointer.0 = Visibility::Visible;
    }
}
#[test]
fn guide_follows_run() {
    let mut d = Day::default();
    let mut r = Ride::default();
    assert_eq!(step(&d, &r), 0);
    r.done = true;
    assert_eq!(step(&d, &r), 1);
    d.phase = Phase::Open;
    for (i, m) in [
        Boarding::Guide,
        Boarding::Boarding,
        Boarding::Close,
        Boarding::Check,
        Boarding::Signal,
        Boarding::Moving,
        Boarding::Exit,
    ]
    .into_iter()
    .enumerate()
    {
        d.mode = m;
        assert_eq!(step(&d, &r), 2 + i);
        assert!(target(2 + i, &d, &r).is_some());
    }
    d.phase = Phase::Summary;
    assert_eq!(step(&d, &r), 9);
}
