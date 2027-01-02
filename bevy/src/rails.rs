// One closed pair of rails per train site. Stations and editor previews use
// exactly the same banked frame as the wheel bogies.
use crate::ride::Track;
use bevy::{
    asset::RenderAssetUsages,
    camera::primitives::{Aabb, MeshAabb},
};
use bevy::{mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology};

const SIDES: usize = 20;
const RADIUS: f32 = 0.055;

// About 16 metres per AABB. Use global row numbers even at the wrap
// so adjoining meshes have identical contact points, normals and wear.
const ROWS: usize = 68;
// Every full section uses the same topology, independent of the
// control points and paint. The last short section has a different
// second-rail offset, so build that separately.
fn section_indices(rows: usize) -> Vec<u16> {
    static FULL: std::sync::OnceLock<Vec<u16>> = std::sync::OnceLock::new();
    let build = || {
        let mut indices = Vec::with_capacity(2 * rows * SIDES * 6);
        for base in [0, (rows + 1) * SIDES] {
            for row in 0..rows {
                for j in 0..SIDES {
                    let at = |r: usize, k: usize| (base + r * SIDES + k % SIDES) as u16;
                    let (a, b, c, d) = (
                        at(row, j),
                        at(row, j + 1),
                        at(row + 1, j + 1),
                        at(row + 1, j),
                    );
                    indices.extend([a, b, c, a, c, d]);
                }
            }
        }
        indices
    };
    if rows == ROWS {
        FULL.get_or_init(build).clone()
    } else {
        build()
    }
}

pub fn sections(track: &Track, theme: usize) -> Vec<Mesh> {
    let count = (track.length / 0.24).ceil() as usize;
    let paint = if theme == 0 {
        Vec3::new(0.23, 0.26, 0.29)
    } else {
        let [r, g, b] = crate::decor::PAINT[[0, 4, 5, 4, 0, 7, 9][theme]];
        Color::srgb(r, g, b).to_linear().to_vec3()
    };
    // Godot's car bogies use vertical guide wheels against the inner
    // face of each tube. Precompute both profiles once per track.
    let rings = [-1.0_f32, 1.].map(|side| {
        std::array::from_fn(|j| {
            let (s, c) = (std::f32::consts::TAU * j as f32 / SIDES as f32).sin_cos();
            let crown = c.max(0.).powi(32);
            let underside = (-c).max(0.).powi(32);
            let guide = (-side * s).max(0.).powi(48);
            let wear = crown + 0.55 * underside + 0.46 * guide;
            let color = paint.lerp(Vec3::new(0.82, 0.84, 0.86), wear);
            (Vec3::new(s, c, 0.), color, 1. - wear)
        })
    });
    (0..count)
        .step_by(ROWS)
        .map(|start| section(track, &rings, start, (count - start).min(ROWS)))
        .collect()
}

fn section(
    track: &Track,
    rings: &[[(Vec3, Vec3, f32); SIDES]; 2],
    start: usize,
    rows: usize,
) -> Mesh {
    let count = (track.length / 0.24).ceil() as usize;
    let mut points = Vec::with_capacity((rows + 1) * SIDES * 2);
    let mut normals = Vec::with_capacity(points.capacity());
    let mut wear_uv = Vec::with_capacity(points.capacity());
    let mut colors = Vec::with_capacity(points.capacity());

    let frames: [Transform; ROWS + 1] = std::array::from_fn(|row| {
        if row > rows {
            return Transform::IDENTITY;
        }
        let i = (start + row) % count;
        track.pose(track.length * i as f32 / count as f32)
    });
    for (x, ring) in [-0.45, 0.45].into_iter().zip(rings) {
        for frame in &frames[..=rows] {
            let center = frame.transform_point(Vec3::new(x, 0.105, 0.));
            // Keep the running band bright, darken oxidised steel near
            // the sleepers. World-space variation closes across the seam.
            let patina = 0.86
                + 0.09 * (center.x * 1.61 + center.z * 0.73).sin()
                + 0.05 * (center.z * 4.13 - center.y).cos();
            for (local, color, edge_factor) in ring {
                let n = frame.rotation * *local;
                points.push((center + n * RADIUS).to_array());
                normals.push(n.to_array());
                // Keep the cool running band clean while the more porous
                // flanks pick up warm oxide. No per-fragment map needed.
                let edge = *edge_factor * (1. - patina);
                // Texel centers for polished steel and weathered paint.
                wear_uv.push([0.25 + 0.5 * edge_factor, 0.5]);
                colors.push([
                    color[0] * (1. - edge * 0.48),
                    color[1] * (1. - edge),
                    color[2] * (1. - edge * 1.36),
                    1.,
                ]);
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, wear_uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U16(section_indices(rows)))
}

#[derive(Clone)]
pub struct Rails {
    pub sections: Vec<(Mesh3d, Aabb)>,
    pub paint: MeshMaterial3d<StandardMaterial>,
}

pub fn upload(
    sections: Vec<Mesh>,
    theme: usize,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Rails {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    // Linear G = roughness, B = metalness. Wheel contact strips are bare
    // steel even on painted tracks. Reuse one lookup across every section.
    let finish: Handle<Image> = if theme == 0 {
        bevy::asset::uuid_handle!("4cfead28-78f4-466f-8d49-c401e77f2192")
    } else {
        bevy::asset::uuid_handle!("aac7ae41-96ff-4149-b405-c6577c0d9478")
    };
    if !images.contains(finish.id()) {
        let (rough, metal) = if theme == 0 { (95, 221) } else { (132, 158) };
        let mut texture = Image::new(
            Extent3d {
                width: 2,
                height: 1,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            vec![0, 46, 251, 255, 0, rough, metal, 255],
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        texture.sampler = bevy::image::ImageSampler::linear();
        images
            .insert(finish.id(), texture)
            .expect("fixed rail image UUID");
    }
    Rails {
        sections: sections
            .into_iter()
            .map(|mut mesh| {
                // A cached preset can be respawned after extraction. Keep
                // its bounds with the handle instead of retaining CPU arrays.
                let bounds = mesh.get_aabb().expect("nonempty rail section");
                mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
                (Mesh3d(meshes.add(mesh)), bounds)
            })
            .collect(),
        paint: MeshMaterial3d(materials.add(StandardMaterial {
            metallic: 1.,
            perceptual_roughness: 1.,
            metallic_roughness_texture: Some(finish),
            ..default()
        })),
    }
}

#[test]
fn wheels_contact_both_closed_tubes() {
    use bevy::mesh::VertexAttributeValues;
    assert!(2 * (ROWS + 1) * SIDES <= u16::MAX as usize);
    for level in 1..=5 {
        let track = Track::load(level);
        let parts = sections(&track, 0);
        let count = (track.length / 0.24).ceil() as usize;
        assert_eq!(
            parts
                .iter()
                .map(|m| m.indices().unwrap().len())
                .sum::<usize>(),
            count * 2 * SIDES * 6
        );
        for (i, m) in parts.iter().enumerate() {
            let next = &parts[(i + 1) % parts.len()];
            assert!(
                m.indices()
                    .unwrap()
                    .iter()
                    .all(|index| index < m.count_vertices())
            );
            for attr in [
                Mesh::ATTRIBUTE_POSITION,
                Mesh::ATTRIBUTE_NORMAL,
                Mesh::ATTRIBUTE_COLOR,
                Mesh::ATTRIBUTE_UV_0,
            ] {
                let a = m.attribute(attr).unwrap().get_bytes();
                let b = next.attribute(attr).unwrap().get_bytes();
                let width = SIDES * a.len() / m.count_vertices();
                for side in 0..2 {
                    let end = (side + 1) * a.len() / 2;
                    let start = side * b.len() / 2;
                    assert_eq!(&a[end - width..end], &b[start..start + width]);
                }
            }
            let Some(VertexAttributeValues::Float32x3(points)) =
                m.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!()
            };
            let Some(VertexAttributeValues::Float32x4(colors)) = m.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!()
            };
            let right = points.len() / 2;
            let inner = SIDES / 4;
            let outer = SIDES - inner;
            assert!(colors[inner][0] > colors[outer][0]);
            assert!(colors[right + outer][0] > colors[right + inner][0]);
            for (start, x) in [(0, -0.45), (points.len() / 2, 0.45)] {
                let frame = track.pose(track.length * (i * ROWS) as f32 / count as f32);
                assert!(
                    Vec3::from(points[start])
                        .distance(frame.transform_point(Vec3::new(x, 0.16, 0.)))
                        < 1e-5
                );
            }
        }
    }
}

#[test]
fn station_view_can_cull_sections_without_removing_track() {
    use bevy::camera::{CameraProjection, primitives::MeshAabb};
    let camera = GlobalTransform::from(crate::walk::Walker::default().view());
    let projection = PerspectiveProjection {
        fov: 72f32.to_radians(),
        aspect_ratio: 1280. / 720.,
        near: 0.05,
        far: 700.,
        ..default()
    };
    let frustum = projection.compute_frustum(&camera);
    let mut total = 0;
    let mut visible = 0;
    for mesh in sections(&Track::default(), 0) {
        let triangles = mesh.indices().unwrap().len() / 3;
        total += triangles;
        if frustum.intersects_obb_identity(&mesh.get_aabb().unwrap()) {
            visible += triangles;
        }
    }
    println!("station rail triangles {visible}/{total}");
    assert!(visible > 0 && visible < total);
}

/// Measure mesh generation separately from the renderer and asset uploads.
#[test]
#[ignore = "manual release timing"]
fn repeated_editor_moves() {
    let mut plan = crate::course::Plan::preset(3);
    let mut track = Track::default();
    let mut elapsed = std::time::Duration::ZERO;
    let mut hash = blake3::Hasher::new();
    for step in 0..400 {
        plan.pts[2][0] = 5. + (step as f32 * 0.07).sin();
        track.install(plan.bake());
        let start = std::time::Instant::now();
        let meshes = std::hint::black_box(sections(&track, step % 7));
        elapsed += start.elapsed();
        for mesh in meshes {
            for (_, attr) in mesh.attributes() {
                hash.update(attr.get_bytes());
            }
            hash.update(mesh.get_index_buffer_bytes().unwrap());
        }
    }
    println!("400 moves: {:?}, geometry {}", elapsed, hash.finalize());
}

#[test]
fn cached_rail_sections_retain_bounds_without_cpu_buffers() {
    let mut meshes = Assets::default();
    let mut materials = Assets::default();
    let mut bytes = 0;
    for level in 1..=5 {
        let sections = sections(&Track::load(level), 0);
        let expected: Vec<_> = sections
            .iter()
            .map(|m| {
                assert!(m.asset_usage.contains(RenderAssetUsages::MAIN_WORLD));
                bytes += m.get_vertex_buffer_size() + m.indices().unwrap().len() * 2;
                m.get_aabb().unwrap()
            })
            .collect();
        let cache = upload(
            sections,
            0,
            &mut meshes,
            &mut materials,
            &mut Assets::default(),
        );
        assert_eq!(cache.sections.len(), expected.len());
        for ((handle, bounds), original) in cache.sections.iter().zip(expected) {
            assert_eq!(bounds.center, original.center);
            assert_eq!(bounds.half_extents, original.half_extents);
            assert_eq!(
                meshes.get(&handle.0).unwrap().asset_usage,
                RenderAssetUsages::RENDER_WORLD
            );
        }
        println!("Through course {level}: {bytes} rail payload bytes");
    }
}
