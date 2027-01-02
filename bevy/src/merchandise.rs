//! Printed sleeves for the promenade drinks and expedition shop tins.
use bevy::{
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

fn label(index: usize) -> Image {
    let ink = [[172, 53, 39], [35, 103, 88], [194, 112, 24], [97, 55, 93]][index];
    let paper = [253, 230, 172];
    let mut bytes = Vec::with_capacity(256 * 96 * 4);
    for y in 0..96 {
        for x in 0..256 {
            // Two medallions so the back seam stays on a solid colour.
            let u = (x % 128) as f32 - 63.5;
            let v = 47.5 - y as f32;
            let radius = u.hypot(v);
            let symbol = match index {
                0 => {
                    (radius < 20.
                        && (u.abs() < 2. || v.abs() < 2. || (u.abs() - v.abs()).abs() < 2.))
                        || (20.0..23.).contains(&radius)
                }
                1 => {
                    (v + u * 0.68).abs() < 10. * (1. - (u / 19.).powi(2))
                        && (v + u * 0.68).abs() > 1.
                }
                2 => v > u.abs() * 1.5 - 19. && v < 13. && (v > u.abs() * 1.5 - 9. || v < -5.),
                _ => u.abs() + v.abs() * 0.55 < 13. || v.abs() + u.abs() * 0.55 < 13.,
            };
            let border = y.min(95 - y);
            let color = if radius < 28. && symbol {
                ink
            } else if radius < 28. || (30.0..32.).contains(&radius) || (4..7).contains(&border) {
                paper
            } else if border < 2 || (u.abs() > 37. && (y == 45 || y == 50)) {
                [222, 166, 76]
            } else {
                ink
            };
            bytes.extend([color[0], color[1], color[2], 255]);
        }
    }
    Image::new(
        Extent3d {
            width: 256,
            height: 96,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
}

fn displays() -> impl Iterator<Item = (Vec3, usize)> {
    let drinks = (0..6).map(|i| (Vec3::new(15.7 + i as f32 * 0.72, 1.32, 16.85), i % 4));
    let goods = (0..3).flat_map(|i| {
        (0..7).map(move |j| {
            (
                Vec3::new(-13.9, 1.78 + i as f32 * 0.55, 14. + j as f32 * 0.6),
                (i + j) % 4,
            )
        })
    });
    drinks.chain(goods)
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let labels: Vec<_> = (0..4)
        .map(|i| {
            mats.add(StandardMaterial {
                base_color_texture: Some(images.add(label(i))),
                perceptual_roughness: 0.52,
                ..default()
            })
        })
        .collect();
    let sleeve = meshes.add(
        Cylinder::new(0.132, 0.27)
            .mesh()
            .resolution(48)
            .without_caps(),
    );
    for (position, index) in displays() {
        commands.spawn((
            Mesh3d(sleeve.clone()),
            MeshMaterial3d(labels[index].clone()),
            Transform::from_translation(position).with_rotation(Quat::from_rotation_y(
                if position.x < 0. {
                    std::f32::consts::FRAC_PI_2
                } else {
                    0.
                },
            )),
        ));
    }
}

#[test]
fn labels_fit_existing_tins() {
    assert_eq!(displays().count(), 27);
    for (p, i) in displays() {
        assert!(i < 4);
        assert!(p.y - 0.135 > if p.x > 0. { 1.11 } else { 1.585 });
    }
    for i in 0..4 {
        let data = label(i).data.unwrap();
        for row in data.chunks_exact(1024) {
            assert_eq!(&row[..512], &row[512..]);
            assert_eq!(&row[..4], &row[1020..]);
        }
    }
}
