//! A single-scene replay. See capture.gd for the binary scene writer.
mod panel;
use bevy::{
    asset::RenderAssetUsages,
    core_pipeline::tonemapping::Tonemapping,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::Indices,
    prelude::*,
    render::{
        RenderPlugin,
        render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::{PresentMode, WindowResolution},
};
use std::{collections::HashMap, env, fs, time::Instant};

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
        let mut image = Image::new(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.bytes(width as usize * height as usize * 4).to_vec(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            ..ImageSamplerDescriptor::linear()
        });
        image
    }
    fn mesh(&mut self) -> Mesh {
        let n = self.int() as usize;
        let k = self.int();
        let positions = self.vectors::<3>(n);
        let uvs = self.vectors::<2>(n);
        let colors = self.vectors::<4>(n);
        let indices: Vec<u32> = (0..k).map(|_| self.int()).collect();
        assert!(k.is_multiple_of(3) && indices.iter().all(|&i| (i as usize) < n));
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let data = fs::read(env::var("PARK_FILE").expect("set PARK_FILE")).unwrap();
    let mut src = Reader(&data);
    assert_eq!(src.bytes(4), b"PRK1");
    let eye = Vec3::from_array(src.vector());
    let forward = Vec3::from_array(src.vector());
    let up = Vec3::from_array(src.vector());
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Tonemapping::None,
        Projection::Perspective(PerspectiveProjection {
            fov: src.float(),
            near: src.float(),
            far: src.float(),
            ..default()
        }),
        Transform::from_translation(eye).looking_to(forward, up),
    ));
    let mut textures = vec![None];
    let mut cache = HashMap::new();
    let mut count = 0;
    loop {
        match src.int() {
            0 => break,
            1 => textures.push(Some(images.add(src.texture()))),
            2 => {
                let id = src.int() as usize;
                let mask = src.int() != 0;
                let mat = cache.entry((id, mask)).or_insert_with(|| {
                    materials.add(StandardMaterial {
                        base_color_texture: textures[id].clone(),
                        unlit: true,
                        cull_mode: None,
                        alpha_mode: if mask {
                            AlphaMode::Mask(0.5)
                        } else {
                            AlphaMode::Opaque
                        },
                        ..default()
                    })
                });
                commands.spawn((Mesh3d(meshes.add(src.mesh())), MeshMaterial3d(mat.clone())));
                count += 1;
            }
            tag => panic!("unknown record {tag}"),
        }
    }
    assert!(count > 0 && src.0.is_empty());
    println!("SURFACES {count}");
}

#[derive(Resource)]
struct Run {
    previous: Option<Instant>,
    times: Vec<u128>,
    frames: usize,
    index: usize,
}

fn measure(mut run: ResMut<Run>, mut exit: MessageWriter<AppExit>, mut commands: Commands) {
    let now = Instant::now();
    let i = run.index;
    if i > 10 && i <= 10 + run.frames {
        let dt = (now - run.previous.unwrap()).as_micros();
        run.times.push(dt);
    }
    run.previous = Some(now);
    run.index += 1;
    if i == 10 + run.frames {
        println!("FRAMES {:?}", run.times);
        if let Ok(path) = env::var("PARK_SHOT") {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
        } else {
            exit.write(AppExit::Success);
        }
    }
    if i >= 20 + run.frames {
        exit.write(AppExit::Success);
    }
}

fn main() {
    App::new()
        .insert_resource(Run {
            index: 0,
            previous: None,
            times: Vec::new(),
            frames: env::var("PARK_FRAMES")
                .unwrap_or_else(|_| "100".into())
                .parse()
                .unwrap(),
        })
        .insert_resource(ClearColor(Color::srgb_u8(136, 186, 221)))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Park Replay".into(),
                        position: bevy::window::WindowPosition::Centered(
                            bevy::window::MonitorSelection::Primary,
                        ),
                        resolution: WindowResolution::new(1280, 720),
                        present_mode: PresentMode::AutoNoVsync,
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                }),
        )
        .add_systems(Startup, (setup, panel::load))
        .add_systems(Update, panel::rebuild)
        .add_systems(Last, measure)
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decodes_capture_header_and_vector() {
        let mut r = Reader(b"PRK1\0\0\x80?\0\0\0\xc0");
        assert_eq!(r.int(), 0x314b5250);
        assert_eq!(r.vector::<2>(), [1., -2.]);
        assert!(r.0.is_empty());
    }

    #[test]
    fn triangle_uses_all_vertex_streams() {
        let mut bytes = vec![];
        for i in [3u32, 3] {
            bytes.extend(i.to_le_bytes());
        }
        bytes.extend([0; 3 * (12 + 8 + 16)]);
        for i in [0u32, 1, 2] {
            bytes.extend(i.to_le_bytes());
        }
        let mut r = Reader(&bytes);
        let mesh = r.mesh();
        assert_eq!(mesh.count_vertices(), 3);
        assert_eq!(mesh.indices().unwrap().len(), 3);
        assert!(r.0.is_empty());
    }
}
