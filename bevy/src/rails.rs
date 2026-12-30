// One closed pair of rails per train site. Stations and editor previews use
// exactly the same banked frame as the wheel bogies.
use crate::ride::Track;
use bevy::{mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology};

const SIDES: usize = 20;
const RADIUS: f32 = 0.055;

fn sweep(track: &Track, theme: usize) -> Mesh {
    let count = (track.length / 0.24).ceil() as usize;
    let mut points = Vec::with_capacity(count * SIDES * 2);
    let mut normals = Vec::with_capacity(points.capacity());
    let mut colors = Vec::with_capacity(points.capacity());
    let mut indices = Vec::with_capacity(points.capacity() * 6);
    let paint = if theme == 0 {
        Vec3::new(0.23, 0.26, 0.29)
    } else {
        let [r, g, b] = crate::decor::PAINT[[0, 4, 5, 4, 0, 7, 9][theme]];
        Color::srgb(r, g, b).to_linear().to_vec3()
    };
    let ring: [_; SIDES] = std::array::from_fn(|j| {
        let (s, c) = (std::f32::consts::TAU * j as f32 / SIDES as f32).sin_cos();
        // Polished running surface and a narrower up-stop wheel contact.
        let wear = c.max(0.).powi(24) + 0.55 * (-c).max(0.).powi(32);
        let color = paint.lerp(Vec3::new(0.84, 0.82, 0.77), wear);
        (Vec3::new(s, c, 0.), color.extend(1.).to_array())
    });
    for x in [-0.45, 0.45] {
        let base = points.len() as u32;
        for i in 0..count {
            let frame = track.pose(track.length * i as f32 / count as f32);
            let center = frame.transform_point(Vec3::new(x, 0.105, 0.));
            // Keep the running band bright, darken oxidised steel near
            // the sleepers. World-space variation closes across the seam.
            let patina = 0.86
                + 0.09 * (center.x * 1.61 + center.z * 0.73).sin()
                + 0.05 * (center.z * 4.13 - center.y).cos();
            for (j, (local, color)) in ring.iter().enumerate() {
                let n = frame.rotation * *local;
                points.push((center + n * RADIUS).to_array());
                normals.push(n.to_array());
                let edge = (1. - local.y.max(0.).powi(16)) * (1. - patina);
                colors.push([
                    color[0] * (1. - edge * 0.68),
                    color[1] * (1. - edge),
                    color[2] * (1. - edge * 1.19),
                    1.,
                ]);
                let at = |row: usize, k: usize| base + ((row % count) * SIDES + k % SIDES) as u32;
                let (a, b, c, d) = (at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j));
                indices.extend([a, b, c, a, c, d]);
            }
        }
    }
    // Use the same vertex layout as opaque park geometry. The untextured
    // rail material ignores these UVs, avoiding a separate shader variant.
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0f32; 2]; points.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}

pub fn pair(
    track: &Track,
    theme: usize,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> (Mesh3d, MeshMaterial3d<StandardMaterial>) {
    (
        Mesh3d(meshes.add(sweep(track, theme))),
        MeshMaterial3d(materials.add(StandardMaterial {
            metallic: if theme == 0 { 0.92 } else { 0.78 },
            perceptual_roughness: if theme == 0 { 0.245 } else { 0.285 },
            ..default()
        })),
    )
}

#[test]
fn wheels_contact_both_closed_tubes() {
    use bevy::mesh::VertexAttributeValues;
    for level in 1..=5 {
        let track = Track::load(level);
        let mesh = sweep(&track, 0);
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!()
        };
        let half = points.len() / 2;
        assert_eq!(mesh.indices().unwrap().len(), 6 * points.len());
        for (start, x) in [(0, -0.45), (half, 0.45)] {
            let p = Vec3::from(points[start]);
            assert!(p.distance(track.pose(0.).transform_point(Vec3::new(x, 0.16, 0.))) < 1e-5);
            assert!(p.distance(Vec3::from(points[start + half - SIDES])) < 0.3);
        }
    }
}
