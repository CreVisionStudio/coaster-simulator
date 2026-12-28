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
        false,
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
    mut current: Local<Option<usize>>,
) {
    let level = day.office.prefab;
    if *current == Some(level) {
        return;
    }
    if track.level != level {
        *track = crate::ride::Track::load(level);
    }
    load(
        &format!("data/park{level}.bin"),
        true,
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
    );
    for e in &rails {
        commands.entity(e).despawn();
    }
    *current = Some(level);
}
fn load(
    path: &str,
    rails: bool,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let data = fs::read(path).expect("Run ./prepare.sh from bevy first");
    let mut src = Reader(&data);
    assert_eq!(src.bytes(4), b"CV01");
    let mut textures = vec![None];
    let mut cache = HashMap::new();
    let mut count = 0;
    let mut guests = Guests(vec![vec![]; 12]);
    loop {
        match src.int() {
            0 => break,
            1 => textures.push(Some(images.add(src.texture()))),
            2 => {
                let part = src.int() as usize;
                let id = src.int() as usize;
                let mask = src.int() != 0;
                let mat = cache.entry((id, mask)).or_insert_with(|| {
                    materials.add(StandardMaterial {
                        base_color_texture: textures[id].clone(),
                        perceptual_roughness: if id == 0 { 0.46 } else { 0.8 },
                        cull_mode: None,
                        alpha_mode: if mask {
                            AlphaMode::Mask(0.5)
                        } else {
                            AlphaMode::Opaque
                        },
                        ..default()
                    })
                });
                if part >= 100 {
                    guests.0[part - 100].push((meshes.add(src.mesh()), mat.clone()));
                    continue;
                }
                let mut entity = commands.spawn((
                    Part(part),
                    Mesh3d(meshes.add(src.mesh())),
                    MeshMaterial3d(mat.clone()),
                ));
                if rails {
                    entity.insert(Rails);
                }
                count += 1;
            }
            tag => panic!("unknown record {tag}"),
        }
    }
    assert!(count > 0 && src.0.is_empty());
    if !rails {
        commands.insert_resource(guests);
    }
    println!("SURFACES {count}");
}
