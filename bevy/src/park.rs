use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::Indices,
    prelude::*,
    render::render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
};
use std::{collections::HashMap, fs};

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> &'a [u8] {
        let (data, next) = self.0.split_at(n);
        self.0 = next;
        data
    }
    fn int(&mut self) -> u32 {
        u32::from_le_bytes(self.bytes(4).try_into().unwrap())
    }
    fn float(&mut self) -> f32 {
        f32::from_bits(self.int())
    }
    fn vector<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| self.float())
    }
    fn vectors<const N: usize>(&mut self, n: usize) -> Vec<[f32; N]> {
        (0..n).map(|_| self.vector()).collect()
    }
    fn texture(&mut self) -> Image {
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
            anisotropy_clamp: 4,
            ..ImageSamplerDescriptor::linear()
        });
        image
    }
    fn mesh(&mut self) -> Mesh {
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
        let indices: Vec<u32> = (0..k).map(|_| self.int()).collect();
        assert!(k.is_multiple_of(3) && indices.iter().all(|&i| (i as usize) < n));
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
    }
}

#[derive(Component)]
pub struct Part(pub usize);
#[derive(Resource, Default)]
pub struct Guests(pub Vec<Vec<(Handle<Mesh>, Handle<StandardMaterial>)>>);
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
    assert_eq!(src.bytes(4), b"CV02");
    let mut textures = vec![None];
    let mut cache = HashMap::new();
    let mut count = 0;
    let mut guests = Guests(vec![vec![]; 12]);
    let mut library = crate::decor::Library::default();
    loop {
        match src.int() {
            0 => break,
            1 => textures.push(Some(images.add(src.texture()))),
            2 => {
                let part = src.int() as usize;
                let id = src.int() as usize;
                let surface = src.int();
                let (mask, roughness, metallic) = surface_properties(surface);
                let mat = cache.entry((id, surface)).or_insert_with(|| {
                    materials.add(StandardMaterial {
                        base_color_texture: textures[id].clone(),
                        perceptual_roughness: roughness,
                        metallic,
                        cull_mode: None,
                        alpha_mode: if mask {
                            AlphaMode::Mask(0.5)
                        } else {
                            AlphaMode::Opaque
                        },
                        ..default()
                    })
                });
                if matches!(layer, Layer::Decor) {
                    library.0[part].push((meshes.add(src.mesh()), mat.clone()));
                    count += 1;
                    continue;
                }
                if part >= 100 {
                    guests.0[part - 100].push((meshes.add(src.mesh()), mat.clone()));
                    continue;
                }
                let mut entity =
                    commands.spawn((Mesh3d(meshes.add(src.mesh())), MeshMaterial3d(mat.clone())));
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
    if matches!(layer, Layer::Park) {
        commands.insert_resource(guests);
    }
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
