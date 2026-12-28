use crate::{
    ride::{Ride, State, Track},
    walk::Walker,
};
use bevy::prelude::*;
#[derive(Component)]
pub struct Status;
pub fn setup(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let font = fonts.add(Font::from_bytes(std::fs::read("data/font.otf").unwrap()));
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
    let value = format!("遺跡探検トロッコ　｜　{message}　{target}");
    if label.0 != value {
        label.0 = value;
    }
}
