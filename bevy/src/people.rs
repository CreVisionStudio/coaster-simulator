//! Shared Rocketbox skins with local-space motion and the original 18m animation LOD.
use crate::{
    day::{Day, Place, car},
    park::Reader,
    ride::{Ride, Track},
    second::Second,
    temple::{OFFSET, Temple},
};
use bevy::{
    mesh::{
        Indices, VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    prelude::*,
    render::render_resource::PrimitiveTopology,
};
use std::{collections::HashMap, fs, sync::OnceLock};
fn people_cell() -> f32 {
    static CELL: OnceLock<f32> = OnceLock::new();
    *CELL.get_or_init(|| {
        std::env::var("COASTER_people_cell()")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.03)
    })
}

struct Motion {
    parents: Vec<usize>,
    clips: Vec<Vec<Transform>>,
}
impl Motion {
    fn load(sex: usize) -> Self {
        let name = ["female", "male"][sex];
        let data = fs::read(format!("data/people/{name}.pose"))
            .expect("Run prepare.sh to pack Rocketbox models");
        let mut src = Reader(&data);
        let n = src.int() as usize;
        let parents = (0..n).map(|_| src.int() as usize).collect();
        let clips = (0..5)
            .map(|_| {
                let count = src.int() as usize * n;
                (0..count)
                    .map(|_| {
                        Transform::from_translation(src.vector::<3>().into())
                            .with_rotation(Quat::from_array(src.vector()).normalize())
                    })
                    .collect()
            })
            .collect();
        assert!(src.0.is_empty());
        Self { parents, clips }
    }
    fn sample(&self, clip: usize, elapsed: f32, bone: usize) -> Transform {
        let frames = &self.clips[clip];
        let n = self.parents.len();
        let at = elapsed * 24.;
        let i = (at as usize * n + bone) % frames.len();
        blend(frames[i], frames[(i + n) % frames.len()], at.fract())
    }
}
fn blend(a: Transform, b: Transform, t: f32) -> Transform {
    Transform::from_translation(a.translation.lerp(b.translation, t))
        .with_rotation(a.rotation.slerp(b.rotation, t))
}
// SK02 places the face and hair first (tools/people.py::model).
const HEAD_PARTS: usize = 2;

fn close_head(distance_squared: f32, was_close: bool) -> bool {
    distance_squared < if was_close { 100. } else { 64. }
}

struct Model {
    heads: Vec<Handle<Mesh>>,
    sex: usize,
    bones: Vec<usize>,
    inverse: Handle<SkinnedMeshInverseBindposes>,
    parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Handle<StandardMaterial>)>,
}
impl Model {
    fn load(
        index: usize,
        meshes: &mut Assets<Mesh>,
        mats: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
        binds: &mut Assets<SkinnedMeshInverseBindposes>,
    ) -> Self {
        let data =
            fs::read(format!("data/people/{index}.skin")).expect("Run prepare.sh for guest models");
        let mut src = Reader(&data);
        assert_eq!(
            src.bytes(4),
            b"SK02",
            "Run ./prepare.sh to update character materials"
        );
        let sex = src.int() as usize;
        let n = src.int() as usize;
        let count = src.int();
        let bones = (0..n).map(|_| src.int() as usize).collect();
        let matrices: Vec<_> = (0..n)
            .map(|_| Mat4::from_cols_array(&src.vector()))
            .collect();
        let inverse = binds.add(SkinnedMeshInverseBindposes::from(matrices));
        let mut parts = vec![];
        let mut heads = Vec::with_capacity(HEAD_PARTS);
        for part in 0..count {
            let n = src.int() as usize;
            let k = src.int();
            let mask = src.int() != 0;
            let maps = src.material(images);
            let tangent = maps.normal_map_texture.is_some().then(|| src.tangents(n));
            let mat = mats.add(StandardMaterial {
                // Mask, not AlphaToCoverage: Eco/Low run with MSAA
                // off, and alpha-to-coverage without MSAA can drop
                // the fragments entirely on some mobile drivers,
                // which made guests invisible on the tablet.
                alpha_mode: if mask {
                    AlphaMode::Mask(0.5)
                } else {
                    AlphaMode::Opaque
                },
                cull_mode: None,
                double_sided: mask,
                // Natural dielectric reflectance, with a softer lobe on skin.
                reflectance: match part {
                    0 => 0.31,
                    1 => 0.34, // Avoid a grey sheen across dark hair.
                    _ => 0.5,
                },
                perceptual_roughness: if maps.metallic_roughness_texture.is_some() {
                    1.
                } else {
                    0.78
                },
                ..maps
            });
            let positions = src.vectors::<3>(n);
            let normals = src.vectors::<3>(n);
            let uvs = src.vectors::<2>(n);
            let joints: Vec<[u16; 4]> = (0..n)
                .map(|_| {
                    std::array::from_fn(|_| {
                        u16::from_le_bytes(src.bytes(2).try_into().unwrap())
                    })
                })
                .collect();
            let weights = src.vectors::<4>(n);
            let indices: Vec<u32> = (0..k).map(|_| src.int()).collect();
            // Keep the original seams, weights and tangents for close-ups.
            // The clustered version is shared by distant actors as before.
            if (part as usize) < HEAD_PARTS {
                let mut head = Mesh::new(PrimitiveTopology::TriangleList, default())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions.clone())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals.clone())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs.clone())
                    .with_inserted_attribute(
                        Mesh::ATTRIBUTE_JOINT_INDEX,
                        VertexAttributeValues::Uint16x4(joints.clone()),
                    )
                    .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights.clone())
                    .with_inserted_indices(Indices::U32(indices.clone()));
                if let Some(t) = &tangent {
                    head.insert_attribute(Mesh::ATTRIBUTE_TANGENT, t.clone());
                }
                heads.push(meshes.add(head));
            }
            let cell = people_cell();
            let mut map = HashMap::with_capacity_and_hasher(n, bevy::platform::hash::FixedHasher);
            let mut remap = vec![0u32; n];
            let mut keep: Vec<usize> = Vec::new();
            for (i, p) in positions.iter().enumerate() {
                let key = (
                    (p[0] / cell).round() as i32,
                    (p[1] / cell).round() as i32,
                    (p[2] / cell).round() as i32,
                );
                remap[i] = *map.entry(key).or_insert_with(|| {
                    keep.push(i);
                    (keep.len() - 1) as u32
                });
            }
            let mut seen = std::collections::HashSet::with_capacity_and_hasher(
                indices.len() / 3, bevy::platform::hash::FixedHasher,
            );
            let mut out: Vec<u32> = Vec::with_capacity(indices.len());
            for t in indices.chunks_exact(3) {
                let (a, b, c) = (
                    remap[t[0] as usize],
                    remap[t[1] as usize],
                    remap[t[2] as usize],
                );
                if a == b || b == c || a == c {
                    continue;
                }
                let mut key = [a, b, c];
                key.sort_unstable();
                if seen.insert((key[0], key[1], key[2])) {
                    out.extend_from_slice(&[a, b, c]);
                }
            }
            let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_POSITION,
                    keep.iter().map(|&i| positions[i]).collect::<Vec<_>>(),
                )
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_NORMAL,
                    keep.iter().map(|&i| normals[i]).collect::<Vec<_>>(),
                )
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_UV_0,
                    keep.iter().map(|&i| uvs[i]).collect::<Vec<_>>(),
                )
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_JOINT_INDEX,
                    VertexAttributeValues::Uint16x4(
                        keep.iter().map(|&i| joints[i]).collect(),
                    ),
                )
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_JOINT_WEIGHT,
                    keep.iter().map(|&i| weights[i]).collect::<Vec<_>>(),
                )
                .with_inserted_indices(Indices::U32(out));
            if let Some(t) = tangent {
                mesh.insert_attribute(
                    Mesh::ATTRIBUTE_TANGENT,
                    keep.iter().map(|&i| t[i]).collect::<Vec<_>>(),
                );
            }
            let mut flat = mats.get(&mat).unwrap().clone();
            flat.normal_map_texture = None;
            flat.occlusion_texture = None;
            flat.metallic_roughness_texture = None;
            flat.unlit = true;
            // Match the park flat materials: unlit + fog washed
            // guests out against the fog colour at Eco/Low.
            flat.fog_enabled = false;
            let flat = mats.add(flat);
            parts.push((meshes.add(mesh), mat, flat));
        }
        assert!(src.0.is_empty());
        Self {
            sex,
            bones,
            inverse,
            parts,
            heads,
        }
    }
}
struct Actor {
    head_entities: Vec<Entity>,
    close: bool,
    root: Entity,
    joints: Vec<Entity>,
    clip: usize,
    elapsed: f32,
    wait: f32,
    transition: f32,
    seen: bool,
    model: usize,
}
impl Actor {
    fn spawn(
        cmd: &mut Commands,
        model: &Model,
        motion: &Motion,
        id: usize,
        xf: Transform,
        clip: usize,
        elapsed: f32,
        close: bool,
    ) -> Self {
        let root = cmd.spawn((xf, Visibility::Visible)).id();
        let mut joints = vec![root; motion.parents.len()];
        for i in (0..joints.len()).rev() {
            let parent = joints.get(motion.parents[i]).copied().unwrap_or(root);
            joints[i] = cmd
                .spawn((ChildOf(parent), motion.sample(clip, elapsed, i)))
                .id();
        }
        let skin = SkinnedMesh {
            inverse_bindposes: model.inverse.clone(),
            joints: model.bones.iter().map(|&i| joints[i]).collect(),
        };
        let mut head_entities = Vec::with_capacity(HEAD_PARTS);
        for (index, (mesh, mat, flat)) in model.parts.iter().enumerate() {
            let head = model.heads.get(index);
            let mesh = if close { head.unwrap_or(mesh) } else { mesh };
            let entity = cmd.spawn((
                ChildOf(root),
                Transform::default(),
                Visibility::Inherited,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat.clone()),
                crate::park::FlatMaterial(mat.clone(), flat.clone()),
                skin.clone(),
                // Skinned meshes move with their joints, not with
                // the bind-pose Aabb Bevy culls against; with GPU
                // preprocessing on some mobile drivers that culled
                // whole guests. The cast is small, so skip culling.
                bevy::camera::visibility::NoFrustumCulling,
            )).id();
            if head.is_some() {
                head_entities.push(entity);
            }
        }
        Self {
            head_entities,
            close,
            root,
            joints,
            clip,
            elapsed,
            wait: 0.,
            transition: 0.,
            seen: true,
            model: id,
        }
    }
    fn pose(
        &mut self,
        motion: &Motion,
        transforms: &mut Query<&mut Transform, Without<Camera3d>>,
        xf: Transform,
        clip: usize,
        dt: f32,
        far: u8,
    ) {
        self.seen = true;
        if self.clip != clip {
            self.clip = clip;
            self.elapsed = 0.;
            self.transition = 0.18;
            self.wait = 0.;
        }
        if let Ok(mut root) = transforms.get_mut(self.root) {
            root.set_if_neq(xf);
        }
        self.elapsed += dt * if clip == 1 { 1.15 } else { 1. };
        self.wait += dt;
        // Far actors update in staggered groups (disnana-style group
        // throttling): near guests pose every frame, mid guests at
        // 10Hz, far guests at 4Hz. Root motion still updates above.
        let interval: f32 = match far {
            0 => 0.,
            1 => 0.1,
            _ => 0.25,
        };
        if (far > 0 || clip == 0) && self.wait < interval.max(0.1) && self.transition <= 0. {
            return;
        }
        let weight = if self.transition > 0. {
            (self.wait / self.transition).min(1.)
        } else {
            1.
        };
        self.transition -= self.wait;
        self.wait = 0.;
        for (i, &joint) in self.joints.iter().enumerate() {
            let mut bone = transforms.get_mut(joint).unwrap();
            let sampled = motion.sample(clip, self.elapsed, i);
            let next = if weight < 1. {
                blend(*bone, sampled, weight)
            } else {
                sampled
            };
            bone.set_if_neq(next);
        }
    }
}
#[derive(Default)]
pub struct Cast {
    models: HashMap<usize, Model>,
    motions: HashMap<usize, Motion>,
    actors: HashMap<(usize, usize), Actor>,
}
fn staff(post: usize, n: usize, t: f32) -> Transform {
    use std::f32::consts::{FRAC_PI_2, PI};
    let (x, y, z, a) = [
        (-6.2, 3.2, 8.25, PI),
        (5.05, 3.2, 4.15, PI),
        (10.6, 0., 17., 0.7),
        (-9.85, 3.2, 4.35, PI),
        (-8.2, 0., 10.9, 0.45),
        (-13.55, 0., 13.15, FRAC_PI_2),
        (11.2, 3.2, 5.95, -FRAC_PI_2),
    ][post];
    Transform::from_translation(
        Vec3::new(x, y + (1.6 * t).sin().abs() * 0.02, z)
            + Vec3::new(a.cos(), 0., -a.sin()) * n as f32 * 0.9,
    )
    .with_rotation(Quat::from_rotation_y(a + (0.45 * t).sin() * 0.14))
}
pub fn update(
    mut cmd: Commands,
    day: Res<Day>,
    site: Res<Temple>,
    r: Res<Ride>,
    track: Res<Track>,
    second: Res<Second>,
    time: Res<Time>,
    cam: Single<&Transform, With<Camera3d>>,
    mut transforms: Query<&mut Transform, Without<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut cast: Local<Cast>,
) {
    let Cast {
        models,
        motions,
        actors,
    } = &mut *cast;
    for a in actors.values_mut() {
        a.seen = false;
    }
    let mut detailed = 0usize;
    let mut show = |slot, i, id, xf: Transform, clip| {
        let model = models
            .entry(id)
            .or_insert_with(|| Model::load(id, &mut meshes, &mut mats, &mut images, &mut binds));
        let motion = motions
            .entry(model.sex)
            .or_insert_with(|| Motion::load(model.sex));
        let key = (slot, i);
        let dist2 = xf.translation.distance_squared(cam.translation);
        if let Some(a) = actors.get_mut(&key) {
            if a.model == id {
                // Only the first 12 guests get per-frame posing;
                // the rest join the throttled groups.
                detailed += 1;
                let close = close_head(dist2, a.close);
                if close != a.close {
                    a.close = close;
                    for (index, &entity) in a.head_entities.iter().enumerate() {
                        let mesh = if close {
                            &model.heads[index]
                        } else {
                            &model.parts[index].0
                        };
                        cmd.entity(entity).insert(Mesh3d(mesh.clone()));
                    }
                }
                let far = if dist2 > 2500. {
                    2
                } else if dist2 > 324. || detailed > 12 {
                    1
                } else {
                    0
                };
                a.pose(motion, &mut transforms, xf, clip, time.delta_secs(), far);
                return;
            }
            cmd.entity(a.root).despawn();
        }
        actors.insert(
            key,
            Actor::spawn(
                &mut cmd,
                model,
                motion,
                id,
                xf,
                clip,
                (i as f32 * 0.431) % 1.5,
                close_head(dist2, false),
            ),
        );
    };
    for (slot, d) in std::iter::once(&*day)
        .chain(day.annex.as_deref())
        .enumerate()
    {
        let other = slot == 1;
        for (i, g) in d.people.iter().enumerate() {
            let seated = g.place == Place::Seated;
            if g.place == Place::Gone
                || (!other && !g.second && r.front && !r.pedal && seated && g.seat < 2)
            {
                continue;
            }
            let (mut xf, clip) = if seated {
                let pose = if other {
                    let Some(t) = &site.track else { continue };
                    t.coach(site.ride.distance, car(g.seat, true), true)
                } else {
                    track.coach(
                        if g.second {
                            second.distance
                        } else {
                            r.distance
                        },
                        car(g.seat, d.office.extra),
                        d.office.extra,
                    )
                };
                (
                    pose * Transform::from_xyz(
                        if g.seat % 2 == 0 { -0.36 } else { 0.36 },
                        0.50,
                        0.44,
                    )
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                    2,
                )
            } else {
                (
                    Transform::from_translation(g.pos).with_rotation(Quat::from_rotation_y(g.yaw)),
                    usize::from(g.walking()),
                )
            };
            if other {
                xf.translation += OFFSET
            }
            show(slot, i, (i * 13 + slot * 3) % 28, xf, clip)
        }
    }
    let mut posts = [0; 7];
    for (i, e) in day.office.staff.iter().enumerate() {
        let xf = staff(e.post, posts[e.post], time.elapsed_secs() + i as f32 * 1.37);
        posts[e.post] += 1;
        show(2, i, 28 + i % 2, xf, 0);
    }
    if r.pedal {
        let a = r.crank;
        let xf = Transform::from_xyz(10.87, 3.36 + (2. * a).sin() * 0.012, 2.6).with_rotation(
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
                * Quat::from_euler(EulerRot::YXZ, 0., 0.06, a.sin() * 0.035),
        );
        show(3, 0, 28, xf, 2);
    }
    actors.retain(|_, a| {
        if !a.seen {
            cmd.entity(a.root).despawn();
        }
        a.seen
    });
}
#[test]
fn skins_and_animation_are_compatible() {
    let motions = [Motion::load(0), Motion::load(1)];
    for m in &motions {
        for (i, p) in m.parents.iter().enumerate() {
            assert!(i < *p && *p <= m.parents.len())
        }
        for (i, clip) in m.clips.iter().enumerate() {
            assert!(
                clip.iter()
                    .all(|xf| xf.translation.is_finite() && xf.rotation.is_normalized())
            );
            assert!(m.sample(i, 100., 0).rotation.is_normalized());
        }
    }
    for i in 0..30 {
        let model = Model::load(
            i,
            &mut default(),
            &mut default(),
            &mut default(),
            &mut default(),
        );
        assert!(
            model
                .bones
                .iter()
                .all(|&j| j < motions[model.sex].parents.len())
        );
        assert_eq!(model.heads.len(), HEAD_PARTS);
        assert!(model.parts.len() > HEAD_PARTS);
    }
}

#[test]
fn walking_uses_game_motion_without_root_drift() {
    for sex in 0..2 {
        let motion = Motion::load(sex);
        let stride = &motion.clips[1];
        let n = motion.parents.len();
        let hip = motion.parents.iter().position(|&p| p == n - 1).unwrap();
        assert!(
            stride
                .chunks_exact(n)
                .all(|pose| pose[hip].translation.z.abs() < 1e-5)
        );
        assert!((0..n).any(|bone| {
            motion
                .sample(1, 0., bone)
                .rotation
                .angle_between(motion.sample(1, 0.5, bone).rotation)
                > 0.3
        }));
        assert!(
            motion.sample(2, 0., hip).translation.y < motion.sample(0, 0., hip).translation.y - 0.2
        );
    }
}

/// Inspect the actual packed surfaces in bind pose without crowd occlusion.
pub fn portraits(
    mut cmd: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut clear: ResMut<ClearColor>,
) {
    let page: usize = std::env::var("CHECK_PORTRAITS").unwrap().parse().unwrap();
    let outfit = std::env::var_os("CHECK_OUTFIT").is_some();
    let pitch = if outfit { 1.93 } else { 0.345 };
    clear.0 = Color::srgb_u8(65, 77, 87);
    cmd.spawn((
        Camera3d::default(),
        bevy::core_pipeline::tonemapping::Tonemapping::ReinhardLuminance,
        crate::light::reflections(&mut images),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                viewport_height: pitch * 3.,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0., 0., 8.),
    ));
    for (x, y, lux) in [(-3., 4., 5800.), (4., 1., 2200.), (2., 3., 3200.)] {
        cmd.spawn((
            DirectionalLight {
                illuminance: lux,
                ..default()
            },
            Transform::from_xyz(x, y, if lux == 3200. { -4. } else { 5. })
                .looking_at(Vec3::ZERO, Vec3::Y),
        ));
    }
    for i in 0..15 {
        let actor = Model::load(
            page * 15 + i,
            &mut meshes,
            &mut mats,
            &mut images,
            &mut binds,
        );
        let center = if outfit {
            0.9
        } else if actor.sex == 0 {
            1.596
        } else {
            1.666
        };
        let pivot = Vec3::new(0., center, if actor.sex == 0 { -0.038 } else { 0.032 });
        let angle: f32 = std::env::var("CHECK_YAW")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.);
        let rot = Quat::from_rotation_y(if outfit {
            0.28
        } else {
            angle + 0.16 * ((i % 3) as f32 - 1.)
        });
        let at = Vec3::new((i % 5) as f32 - 2., 1. - (i / 5) as f32, 0.) * pitch;
        for (index, (handle, material, _)) in actor.parts.into_iter().enumerate() {
            let handle = actor.heads.get(index).cloned().unwrap_or(handle);
            let mut mesh = meshes.get_mut(&handle).unwrap();
            mesh.remove_attribute(Mesh::ATTRIBUTE_JOINT_INDEX);
            mesh.remove_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT);
            if !outfit {
                let Some(Indices::U32(ids)) = mesh.remove_indices() else {
                    unreachable!()
                };
                let Some(VertexAttributeValues::Float32x3(points)) =
                    mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
                else {
                    unreachable!()
                };
                let crop = ids
                    .chunks_exact(3)
                    .filter(|f| f.iter().any(|&j| points[j as usize][1] > center - 0.152))
                    .flatten()
                    .copied()
                    .collect::<Vec<_>>();
                if crop.is_empty() {
                    continue;
                }
                for point in points {
                    point[1] = point[1].max(center - 0.152);
                }
                mesh.insert_indices(Indices::U32(crop));
            }
            cmd.spawn((
                Mesh3d(handle),
                MeshMaterial3d(material),
                Transform::from_translation(at - rot * pivot).with_rotation(rot),
            ));
        }
    }
}

#[test]
fn head_lod_has_a_two_metre_dead_band() {
    assert!(close_head(49., false));
    assert!(!close_head(81., false));
    assert!(close_head(81., true));
    assert!(!close_head(100., true));
}
