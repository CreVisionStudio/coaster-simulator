use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::Indices,
    prelude::*,
    render::render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
};
use std::{collections::HashMap, fs};

pub(crate) struct Reader<'a>(pub(crate) &'a [u8]);

impl<'a> Reader<'a> {
    pub(crate) fn bytes(&mut self, n: usize) -> &'a [u8] {
        let (data, next) = self.0.split_at(n);
        self.0 = next;
        data
    }
    pub(crate) fn int(&mut self) -> u32 {
        u32::from_le_bytes(self.bytes(4).try_into().unwrap())
    }
    fn float(&mut self) -> f32 {
        f32::from_bits(self.int())
    }
    pub(crate) fn vector<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| self.float())
    }
    pub(crate) fn vectors<const N: usize>(&mut self, n: usize) -> Vec<[f32; N]> {
        (0..n).map(|_| self.vector()).collect()
    }
    pub(crate) fn texture(&mut self) -> Image {
        let width = self.int();
        let height = self.int();
        let levels = self.int();
        let size = (0..levels)
            .map(|i| (width >> i).max(1) * (height >> i).max(1) * 4)
            .sum::<u32>();
        let mut image = Image::new_uninit(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_descriptor.mip_level_count = levels;
        image.data = Some(self.bytes(size as usize).to_vec());
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            anisotropy_clamp: 2,
            ..ImageSamplerDescriptor::linear()
        });
        image
    }
    pub(crate) fn material(&mut self, images: &mut Assets<Image>) -> StandardMaterial {
        let color = images.add(self.texture());
        let flags = self.int();
        assert!(flags <= 3);
        let mut linear = || {
            let mut image = self.texture();
            image.texture_descriptor.format = TextureFormat::Rgba8Unorm;
            images.add(image)
        };
        let normal = (flags & 1 != 0).then(&mut linear);
        let orm = (flags & 2 != 0).then(&mut linear);
        StandardMaterial {
            base_color_texture: Some(color),
            normal_map_texture: normal,
            occlusion_texture: orm.clone(),
            metallic_roughness_texture: orm,
            ..default()
        }
    }
    pub(crate) fn tangents(&mut self, n: usize) -> Vec<[f32; 4]> {
        (0..n)
            .map(|_| std::array::from_fn(|_| self.bytes(1)[0] as i8 as f32 / 127.))
            .collect()
    }
    fn mesh(&mut self, mapped: bool) -> Mesh {
    fn mesh(&mut self) -> (Mesh, Vec3, Vec3) {
        let n = self.int() as usize;
        let k = self.int();
        let positions = self.vectors::<3>(n);
        let normals: Vec<[f32; 3]> = (0..n)
            .map(|_| std::array::from_fn(|_| self.bytes(1)[0] as i8 as f32 / 127.))
            .collect();
        let uvs = self.vectors::<2>(n);
        let colors: Vec<[f32; 4]> = (0..n)
            .map(|_| std::array::from_fn(|_| self.bytes(1)[0] as f32 / 255.))
            .collect();
        let tangent = mapped.then(|| self.tangents(n));
        let indices: Vec<u32> = (0..k).map(|_| self.int()).collect();
        assert!(k.is_multiple_of(3) && indices.iter().all(|&i| (i as usize) < n));
        let mut mesh = Mesh::new(
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in &positions {
            lo = lo.min(Vec3::from(*p));
            hi = hi.max(Vec3::from(*p));
        }
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices));
        if let Some(t) = tangent {
            mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, t);
        }
        mesh
        (mesh, lo, hi)
    }
}

#[derive(Component)]
pub struct Part(pub usize);
pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    load(
        "data/park.bin",
        Layer::Park,
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
    );
}
#[derive(Component)]
pub struct Rails;
pub fn change_track(
    day: Res<crate::day::Day>,
    mut track: ResMut<crate::ride::Track>,
    rails: Query<Entity, With<Rails>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut current: Local<Option<(usize, usize, Option<crate::course::Plan>)>>,
) {
    let level = day.office.prefab;
    let theme = day.office.decor.themes[0];
    let design = day
        .editor
        .as_ref()
        .filter(|e| !e.temple)
        .map(|e| &e.plan)
        .or(day.office.custom.as_ref());
    if current
        .as_ref()
        .is_some_and(|(l, k, p)| *k == theme && *l == level && p.as_ref() == design)
    {
        return;
    }
    if let Some(plan) = design {
        track.level = level;
        track.install(plan.bake());
        let rail = meshes.add(crate::course::mesh(&track, plan.steel, theme));
        commands.spawn((
            Rails,
            Mesh3d(rail),
            MeshMaterial3d(materials.add(StandardMaterial {
                metallic: if plan.steel { 0.55 } else { 0.15 },
                perceptual_roughness: 0.48,
                cull_mode: None,
                ..default()
            })),
        ));
    } else {
        if current.is_some() || track.level != level {
            *track = crate::ride::Track::load(level);
        }
        load(
            &format!("data/park{level}.bin"),
            Layer::Primary,
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut images,
        );
    }
    commands.spawn((
        Rails,
        crate::rails::pair(&track, theme, &mut meshes, &mut materials),
    ));
    for e in &rails {
        commands.entity(e).despawn();
    }
    *current = Some((level, theme, design.cloned()));
}
pub enum Layer {
    Decor,
    Park,
    Primary,
    Station,
    Secondary,
}
pub fn load(
    path: &str,
    layer: Layer,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let data = fs::read(path).expect("Run ./prepare.sh from bevy first");
    let mut src = Reader(&data);
    assert_eq!(
        src.bytes(4),
        b"CV03",
        "Run ./prepare.sh to update park materials"
    );
    let mut textures = vec![StandardMaterial::default()];
    let mut cache = HashMap::new();
    let mut count = 0;
    let mut library = crate::decor::Library::default();
    loop {
        match src.int() {
            0 => break,
            1 => textures.push(src.material(images)),
            2 => {
                let part = src.int() as usize;
                let id = src.int() as usize;
                let surface = src.int();
                let (mask, roughness, metallic) = surface_properties(surface);
                let mapped = textures[id].normal_map_texture.is_some();
                let mat = cache.entry((id, surface)).or_insert_with(|| {
                    materials.add(StandardMaterial {
                        perceptual_roughness: roughness,
                        metallic,
                        cull_mode: None,
                        double_sided: surface & (1 << 11) != 0,
                        alpha_mode: if surface & (1 << 11) != 0 {
                            AlphaMode::Mask(0.42)
                        } else if mask {
                        cull_mode: if mask { None } else { Some(bevy::render::render_resource::Face::Back) },
                        alpha_mode: if mask {
                            AlphaMode::Mask(0.5)
                        } else {
                            AlphaMode::Opaque
                        },
                        ..textures[id].clone()
                    })
                });
                if matches!(layer, Layer::Decor) {
                    library.0[part].push((meshes.add(src.mesh(mapped)), mat.clone()));
                    library.0[part].push((meshes.add(src.mesh().0), mat.clone()));
                    count += 1;
                    continue;
                }
                if part >= 100 {
                    let _ = src.mesh(mapped);
                    continue;
                }
                let mut entity = commands.spawn((
                    Mesh3d(meshes.add(src.mesh(mapped))),
                    MeshMaterial3d(mat.clone()),
                ));
                let (mesh, lo, hi) = src.mesh();
                let diag = (hi - lo).length();
                // Meshes are RENDER_WORLD-only, so Bevy cannot derive an
                // Aabb from CPU data; without one frustum culling and
                // VisibilityRange have nothing to test against and every
                // mesh draws every frame. Supply it from the baked bounds.
                let mut entity = commands.spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(mat.clone()),
                    bevy::camera::primitives::Aabb::from_min_max(lo, hi),
                ));
                // Distance culling by mesh size: small props are invisible
                // long before the camera far plane, and the baked park is
                // ~3.5M triangles across ~1300 meshes, so dropping far
                // small meshes is the biggest cheap win on weak GPUs.
                let end = if diag < 2. {
                    90.
                } else if diag < 6. {
                    150.
                } else if diag < 16. {
                    240.
                } else {
                    f32::INFINITY
                };
                if end.is_finite() {
                    entity.insert(bevy::camera::visibility::VisibilityRange {
                        start_margin: 0. ..0.,
                        end_margin: end..end,
                        use_aabb: true,
                    });
                }
                // Tiny meshes contribute nothing readable to shadow maps.
                if diag < 1.5 {
                    entity.insert(bevy::light::NotShadowCaster);
                }
                if matches!(layer, Layer::Station) {
                    entity.insert(crate::temple::Station(if part == 91 { 0 } else { part }));
                    if part == 91 {
                        entity.insert(crate::decor::Ruins(1));
                    }
                } else if matches!(layer, Layer::Secondary) {
                    entity.insert((
                        crate::temple::TempleRails,
                        Transform::from_translation(crate::temple::OFFSET),
                    ));
                } else if part == 90 {
                    entity.insert(crate::decor::Ruins(0));
                } else if part != 0 {
                    entity.insert(Part(part));
                }
                if matches!(layer, Layer::Primary) {
                    entity.insert(Rails);
                }
                count += 1;
            }
            tag => panic!("unknown record {tag}"),
        }
    }
    assert!(count > 0 && src.0.is_empty());
    if matches!(layer, Layer::Decor) {
        commands.insert_resource(library);
    }
    println!("SURFACES {count}");
}

fn surface_properties(key: u32) -> (bool, f32, f32) {
    // Bit 0 is alpha cutout. The next two fields hold 5-bit material factors.
    (
        key & 1 != 0,
        ((key >> 1) & 31) as f32 / 31.,
        ((key >> 6) & 31) as f32 / 31.,
    )
}
#[test]
fn separate_alpha_and_material_channels() {
    assert_eq!(surface_properties(63), (true, 1., 0.));
    let (mask, rough, metal) = surface_properties((9 << 1) | (31 << 6));
    assert!(!mask && (rough - 0.28).abs() < 0.02 && metal == 1.);
}
