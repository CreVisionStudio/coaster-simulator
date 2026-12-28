use bevy::prelude::*;
use std::{env, fs};

#[derive(Resource)]
pub struct Panel {
    layout: String,
    font: Handle<Font>,
}

#[derive(Component)]
pub struct Control;

pub fn load(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let layout = fs::read_to_string(format!("{}.tsv", env::var("PARK_FILE").unwrap())).unwrap();
    let font = fonts.add(Font::from_bytes(
        fs::read(env::var("PARK_FONT").unwrap()).unwrap(),
    ));
    assert!(layout.contains("管理"));
    commands.insert_resource(Panel { layout, font });
}

// Re-create the panel on entry and every 20 measured frames to repeatedly
// exercise the same management UI creation work in both engines.
pub fn rebuild(
    mut commands: Commands,
    panel: Res<Panel>,
    controls: Query<Entity, With<Control>>,
    run: Res<super::Run>,
) {
    if run.index != 0 && (run.index <= 10 || !(run.index - 11).is_multiple_of(20)) {
        return;
    }
    for entity in &controls {
        commands.entity(entity).despawn();
    }
    for line in panel.layout.lines() {
        let row: Vec<_> = line.splitn(9, '\t').collect();
        let value = |i: usize| row[i].parse::<f32>().unwrap();
        let color = |i: usize| Color::from(Srgba::hex(row[i]).unwrap());
        let mut node = commands.spawn((
            Control,
            Node {
                position_type: PositionType::Absolute,
                left: px(value(0)),
                top: px(value(1)),
                width: px(value(2) + if value(6) == 18.0 { 4.0 } else { 0.0 }),
                height: px(value(3)),
                overflow: Overflow::clip(),
                align_items: AlignItems::Center,
                justify_content: match row[7] {
                    "1" => JustifyContent::Center,
                    "2" => JustifyContent::End,
                    _ => JustifyContent::Start,
                },
                ..default()
            },
            BackgroundColor(color(4)),
        ));
        if !row[8].is_empty() {
            node.with_children(|parent| {
                parent.spawn((
                    Text::new(row[8].replace("\\n", "\n")),
                    if value(3) < 2.0 * value(6) {
                        TextLayout::no_wrap()
                    } else {
                        TextLayout::default()
                    },
                    TextFont {
                        font: panel.font.clone().into(),
                        font_size: FontSize::Px(value(6)),
                        ..default()
                    },
                    TextColor(color(5)),
                ));
            });
        }
    }
}
