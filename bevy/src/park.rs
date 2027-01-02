use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::Indices,
    prelude::*,
    render::render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
};
use std::{collections::HashMap, fs};

pub(crate) struct Reader<'a>(pub(crate) &'a [u8]);

// Keep the stone paving sharp at grazing angles. Leave packed
// normal/ORM maps, small props and unlit cards on the cheaper sampler.
fn filter_surface_color(image: &mut Image, flags: u32) {
    let desc = &image.texture_descriptor;
    if flags != 0
        && desc.size.width.max(desc.size.height) >= 2048
        && desc.mip_level_count > 1
        && let ImageSampler::Descriptor(sampler) = &mut image.sampler
    {
        sampler.anisotropy_clamp = 2;
    }
}

#[test]
fn anisotropy_is_limited_to_large_mipmapped_surface_colors() {
    for (width, levels, flags, expected) in [
        (2048, 12, 3, 2),
        (1024, 11, 1, 1),
        (2048, 12, 0, 1),
        (2048, 1, 3, 1),
        (512, 10, 3, 1),
    ] {
        let mut image = Image::default();
        image.texture_descriptor.size.width = width;
        image.texture_descriptor.mip_level_count = levels;
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
        filter_surface_color(&mut image, flags);
        let ImageSampler::Descriptor(sampler) = image.sampler else {
            panic!("missing sampler");
        };
        assert_eq!(sampler.anisotropy_clamp, expected);
    }
}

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
        self.bytes(n.checked_mul(size_of::<[f32; N]>()).unwrap())
            .as_chunks::<4>()
            .0
            .as_chunks::<N>()
            .0
            .iter()
            .map(|v| v.map(f32::from_le_bytes))
            .collect()
    }
    // Consume a whole attribute at once. Packed records are not necessarily aligned.
    fn packed<const N: usize>(&mut self, n: usize) -> &'a [[u8; N]] {
        self.bytes(n.checked_mul(N).unwrap()).as_chunks::<N>().0
    }
    fn signed<const N: usize>(&mut self, n: usize) -> Vec<[f32; N]> {
        self.packed::<N>(n)
            .iter()
            .map(|v| v.map(|x| x as i8 as f32 / 127.))
            .collect()
    }
    fn texture_size(&mut self) -> (u32, u32, u32, usize) {
        let width = self.int();
        let height = self.int();
        let levels = self.int();
        let size = (0..levels)
            .map(|i| (width >> i).max(1) * (height >> i).max(1) * 4)
            .sum::<u32>();
        (width, height, levels, size as usize)
    }
    fn texture_data(&mut self) -> (u32, u32, u32, &'a [u8]) {
        let (width, height, levels, size) = self.texture_size();
        (width, height, levels, self.bytes(size))
    }
    pub(crate) fn texture(&mut self) -> Image {
        let (width, height, levels, bytes) = self.texture_data();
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
        image.data = Some(bytes.to_vec());
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            anisotropy_clamp: 1,
            ..ImageSamplerDescriptor::linear()
        });
        image
    }
    pub(crate) fn material(&mut self, images: &mut Assets<Image>) -> StandardMaterial {
        let mut color = self.texture();
        let flags = self.int();
        assert!(flags <= 3);
        filter_surface_color(&mut color, flags);
        let color = images.add(color);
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
        self.signed(n)
    }
    fn mesh(&mut self, mapped: bool) -> RawMesh {
        let n = self.int() as usize;
        let k = self.int();
        let positions = self.vectors::<3>(n);
        let normals: Vec<[f32; 3]> = self.signed(n);
        let uvs = self.vectors::<2>(n);
        let colors: Vec<[f32; 4]> = self
            .packed::<4>(n)
            .iter()
            .map(|v| v.map(|x| x as f32 / 255.))
            .collect();
        let tangents = mapped.then(|| self.tangents(n));
        let mut indices: Vec<u32> = self
            .packed::<4>(k as usize)
            .iter()
            .copied()
            .map(u32::from_le_bytes)
            .collect();
        assert!(k.is_multiple_of(3) && indices.iter().all(|&i| (i as usize) < n));
        // The dense overlay batches in older CV03 files can repeat a
        // triangle thousands of times. Skip hashing ordinary surfaces.
        if indices.len() > 6 * n {
            unique_faces(&mut indices);
        }
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for &p in &positions {
            lo = lo.min(Vec3::from(p));
            hi = hi.max(Vec3::from(p));
        }
        if positions.is_empty() {
            lo = Vec3::ZERO;
            hi = Vec3::ZERO;
        }
        RawMesh {
            positions,
            normals,
            uvs,
            colors,
            tangents,
            indices,
            lo,
            hi,
        }
    }
}

// Index equality implies all attributes match. Preserve winding, seams,
// coincident vertices with different shading, and first-use draw order.
fn unique_faces(indices: &mut Vec<u32>) {
    let mut seen =
        std::collections::HashSet::<[u32; 3], bevy::platform::hash::FixedHasher>::default();
    let mut write = 0;
    for read in (0..indices.len()).step_by(3) {
        let [a, b, c] = [indices[read], indices[read + 1], indices[read + 2]];
        if a == b || b == c || c == a {
            continue;
        }
        let key = if a < b && a < c {
            [a, b, c]
        } else if b < c {
            [b, c, a]
        } else {
            [c, a, b]
        };
        if seen.insert(key) {
            indices.copy_within(read..read + 3, write);
            write += 3;
        }
    }
    indices.truncate(write);
}

// pack.py already welds identical attribute tuples. A position alone
// cannot identify a vertex across UV islands, hard edges or leaf cards.
pub(crate) struct RawMesh {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    tangents: Option<Vec<[f32; 4]>>,
    indices: Vec<u32>,
    pub lo: Vec3,
    pub hi: Vec3,
}
impl RawMesh {
    fn append(&mut self, other: RawMesh) {
        let base = self.positions.len() as u32;
        self.positions.extend(other.positions);
        self.normals.extend(other.normals);
        self.uvs.extend(other.uvs);
        self.colors.extend(other.colors);
        match (&mut self.tangents, other.tangents) {
            (Some(a), Some(b)) => a.extend(b),
            (a @ None, b) => *a = b,
            _ => {}
        }
        self.indices.extend(other.indices.iter().map(|i| i + base));
        self.lo = self.lo.min(other.lo);
        self.hi = self.hi.max(other.hi);
    }
    // Source meshes may contain unreferenced vertices.
    // Preserve triangle order and every attribute of each referenced vertex.
    fn compact(&mut self) {
        if self.indices.is_empty() {
            return;
        }
        let mut remap = vec![u32::MAX; self.positions.len()];
        for &index in &self.indices {
            remap[index as usize] = 0;
        }
        let mut dst = 0;
        for (src, index) in remap.iter_mut().enumerate() {
            if *index == u32::MAX {
                continue;
            }
            *index = dst as u32;
            if src != dst {
                self.positions[dst] = self.positions[src];
                self.normals[dst] = self.normals[src];
                self.uvs[dst] = self.uvs[src];
                self.colors[dst] = self.colors[src];
                if let Some(t) = &mut self.tangents {
                    t[dst] = t[src];
                }
            }
            dst += 1;
        }
        if dst == self.positions.len() {
            return;
        }
        self.positions.truncate(dst);
        self.normals.truncate(dst);
        self.uvs.truncate(dst);
        self.colors.truncate(dst);
        if let Some(t) = &mut self.tangents {
            t.truncate(dst);
        }
        for index in &mut self.indices {
            *index = remap[*index as usize];
        }
    }
    pub(crate) fn into_mesh(mut self) -> Mesh {
        let before = self.positions.len();
        self.compact();
        self.upload_mesh(before)
    }
    fn upload_mesh(self, before: usize) -> Mesh {
        if std::env::var_os("COASTER_TRI_LOG").is_some() {
            println!("VERTICES {before} {}", self.positions.len());
            println!("MESH triangles={}", self.indices.len() / 3);
        }
        let verts = self.positions.len();
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        let mut mesh = if verts < 65536 {
            mesh.with_inserted_indices(Indices::U16(
                self.indices.iter().map(|&i| i as u16).collect(),
            ))
        } else {
            mesh.with_inserted_indices(Indices::U32(self.indices))
        };
        if let Some(t) = self.tangents {
            mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, t);
        }
        mesh
    }
    // Split only expensive static batches. Keep small meshes together to
    // limit draw calls. Each triangle belongs to one cell; no clipping or
    // welding across seams. Positions remain relative to the original
    // batch center so shadow and distance transitions stay synchronized.
    fn spatial_parts(self) -> (Option<Vec3>, Vec<Self>) {
        let size = self.hi - self.lo;
        let cells = |span: f32| (span / 5.).round().clamp(1., 4.) as usize;
        let (nx, nz) = (cells(size.x), cells(size.z));
        if self.indices.len() < 6000 * 3 || nx * nz == 1 {
            return (None, vec![self]);
        }
        let center = self.center();
        let mut bins = vec![Vec::new(); nx * nz];
        for tri in self.indices.chunks_exact(3) {
            let cell = |axis: usize, n: usize| {
                if n == 1 {
                    return 0;
                }
                let mean = tri
                    .iter()
                    .map(|&i| self.positions[i as usize][axis])
                    .sum::<f32>()
                    / 3.;
                (((mean - self.lo[axis]) * n as f32 / size[axis]) as usize).min(n - 1)
            };
            bins[cell(0, nx) + nx * cell(2, nz)].extend_from_slice(tri);
        }
        if bins.iter().filter(|b| !b.is_empty()).count() < 2 {
            return (None, vec![self]);
        }
        let mut remap = vec![u32::MAX; self.positions.len()];
        let mut pieces = Vec::new();
        for mut indices in bins.into_iter().filter(|b| !b.is_empty()) {
            let mut sources = Vec::new();
            for index in &mut indices {
                let src = *index as usize;
                if remap[src] == u32::MAX {
                    remap[src] = sources.len() as u32;
                    sources.push(src);
                }
                *index = remap[src];
            }
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = Vec3::splat(f32::NEG_INFINITY);
            let positions = sources
                .iter()
                .map(|&i| {
                    remap[i] = u32::MAX;
                    let p = Vec3::from(self.positions[i]) - center;
                    lo = lo.min(p);
                    hi = hi.max(p);
                    p.to_array()
                })
                .collect();
            pieces.push(Self {
                positions,
                indices,
                lo,
                hi,
                normals: sources.iter().map(|&i| self.normals[i]).collect(),
                uvs: sources.iter().map(|&i| self.uvs[i]).collect(),
                colors: sources.iter().map(|&i| self.colors[i]).collect(),
                tangents: self
                    .tangents
                    .as_ref()
                    .map(|t| sources.iter().map(|&i| t[i]).collect()),
            });
        }
        (Some(center), pieces)
    }
    fn diag(&self) -> f32 {
        (self.hi - self.lo).length()
    }
    fn center(&self) -> Vec3 {
        (self.lo + self.hi) * 0.5
    }
}

#[derive(Component)]
pub struct Part(pub usize);
/// Full PBR material and a flat variant without normal/occlusion/
/// roughness maps. The quality tiers swap to the flat variant at
/// Eco/Low, where fragment cost matters more than surface detail.
#[derive(Component)]
pub struct FlatMaterial(pub Handle<StandardMaterial>, pub Handle<StandardMaterial>);
pub fn setup(
    day: Res<crate::day::Day>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut courses = CourseCache::default();
    if day.office.custom.is_none() {
        courses.prepare(&mut images);
    }
    let start = std::time::Instant::now();
    load_geometry(
        start,
        "data/park.bin",
        baked("data/park.bin", &mut courses.maps),
        vec![StandardMaterial::default()],
        Layer::Park,
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
    );
    commands.insert_resource(courses);
}
#[derive(Component)]
pub struct Rails;
#[derive(Component)]
pub struct PrefabChunk(usize);

// CV03 writes its complete texture table before the geometry. Texture order
// varies by course, so match entire records, including all maps and mips.
enum CourseMaterial {
    Shared(StandardMaterial),
    Packed(std::sync::Arc<[u8]>),
}

// Index immutable materials by the complete encoded record, including
// dimensions, flags and every mip. Keep handles, not a second CPU copy.
#[derive(Default)]
struct SurfaceMaps(HashMap<blake3::Hash, StandardMaterial>);

impl SurfaceMaps {
    fn get(&mut self, record: &[u8], images: &mut Assets<Image>) -> StandardMaterial {
        self.0
            .entry(blake3::hash(record))
            .or_insert_with(|| Reader(record).material(images))
            .clone()
    }
}

type ReadyCourse = (Vec<StandardMaterial>, Vec<Surface>);

struct Surface {
    part: usize,
    id: usize,
    flags: u32,
    mesh: RawMesh,
}

// Retain only the largest CV03 record while building the render assets.
// Reader still handles the packed attributes and the full material cache key.
struct ParkStream<R> {
    input: R,
    remaining: u64,
    buffer: Vec<u8>,
    used: usize,
}

impl<R: std::io::Read> ParkStream<R> {
    fn new(input: R, length: u64) -> Self {
        let (stream, magic) = Self::open(input, length);
        assert_eq!(&magic, b"CV03", "Run ./prepare.sh to update park materials");
        stream
    }

    fn open(mut input: R, length: u64) -> (Self, [u8; 4]) {
        let mut magic = [0; 4];
        input.read_exact(&mut magic).expect("missing park header");
        (
            Self {
                input,
                remaining: length.checked_sub(4).unwrap(),
                buffer: Vec::new(),
                used: 0,
            },
            magic,
        )
    }

    fn int(&mut self) -> u32 {
        self.remaining = self.remaining.checked_sub(4).expect("missing park field");
        let mut bytes = [0; 4];
        self.input
            .read_exact(&mut bytes)
            .expect("missing park field");
        u32::from_le_bytes(bytes)
    }

    fn append(&mut self, count: usize) -> &[u8] {
        // Reject invalid counts before resizing the reusable scratch space.
        self.remaining = self
            .remaining
            .checked_sub(count as u64)
            .expect("truncated park record");
        let start = self.used;
        self.used = start.checked_add(count).unwrap();
        if self.used > self.buffer.len() {
            self.buffer.resize(self.used, 0);
        }
        let bytes = &mut self.buffer[start..self.used];
        self.input.read_exact(bytes).expect("truncated park record");
        bytes
    }

    fn texture(&mut self) {
        let mut header = Reader(self.append(12));
        let bytes = header.texture_size().3;
        self.append(bytes);
    }

    fn material_record(&mut self) -> (&[u8], bool) {
        self.used = 0;
        self.texture();
        let flags = Reader(self.append(4)).int();
        assert!(flags <= 3);
        for _ in 0..flags.count_ones() {
            self.texture();
        }
        (&self.buffer[..self.used], flags & 1 != 0)
    }

    fn mesh_record(&mut self, mapped: bool) -> &[u8] {
        self.used = 0;
        let mut header = Reader(self.append(8));
        let vertices = u64::from(header.int());
        let indices = u64::from(header.int());
        let stride = if mapped { 31 } else { 27 };
        let size = vertices * stride + indices * 4;
        self.append(size.try_into().expect("truncated park record"));
        &self.buffer[..self.used]
    }
}

fn baked<'a>(path: &str, maps: &'a mut SurfaceMaps) -> Geometry<'a> {
    let file = fs::File::open(path).expect("Run ./prepare.sh from bevy first");
    let length = file.metadata().expect("park file size").len();
    Geometry::Baked(
        ParkStream::new(std::io::BufReader::with_capacity(128 * 1024, file), length),
        maps,
    )
}

enum Geometry<'a> {
    Baked(
        ParkStream<std::io::BufReader<fs::File>>,
        &'a mut SurfaceMaps,
    ),
    Course(std::vec::IntoIter<Surface>),
}

#[cfg(test)]
impl<'a> Reader<'a> {
    fn material_record(&mut self) -> (&'a [u8], bool) {
        let begin = self.0;
        self.texture_data();
        let flags = self.int();
        assert!(flags <= 3);
        for _ in 0..flags.count_ones() {
            self.texture_data();
        }
        (&begin[..begin.len() - self.0.len()], flags & 1 != 0)
    }
}

struct CourseFile {
    table: Vec<CourseMaterial>,
    geometry: Vec<Surface>,
}

impl CourseFile {
    fn read(level: usize, shared: &[StandardMaterial]) -> std::io::Result<Self> {
        let file = fs::File::open(format!("data/park{level}.bin"))?;
        let length = file.metadata()?.len();
        let (mut src, version) =
            ParkStream::open(std::io::BufReader::with_capacity(128 * 1024, file), length);
        let linked = &version == b"CV04";
        assert!(
            &version == b"CV03" || (linked && level != 1),
            "Run ./prepare.sh"
        );
        let mut table = Vec::new();
        let mut mapped = vec![false];
        let mut geometry = Vec::new();
        // Keep one scratch record while decoding instead of retaining the
        // course file alongside its packed maps and expanded vertex arrays.
        loop {
            match src.int() {
                0 => break,
                3 if linked && geometry.is_empty() => {
                    let mat = &shared[src.int() as usize];
                    mapped.push(mat.normal_map_texture.is_some());
                    table.push(CourseMaterial::Shared(mat.clone()));
                }
                1 if geometry.is_empty() => {
                    let (record, normal) = src.material_record();
                    mapped.push(normal);
                    table.push(CourseMaterial::Packed(record.into()));
                }
                2 => {
                    let part = src.int() as usize;
                    let id = src.int() as usize;
                    let flags = src.int();
                    let mesh = Reader(src.mesh_record(mapped[id])).mesh(mapped[id]);
                    geometry.push(Surface {
                        part,
                        id,
                        flags,
                        mesh,
                    });
                }
                tag => panic!("unknown course record {tag}"),
            }
        }
        assert_eq!(src.remaining, 0);
        Ok(Self { table, geometry })
    }
}

struct PreparedRails {
    track: crate::ride::Track,
    theme: usize,
    sections: Vec<Mesh>,
}

#[derive(Default, Resource)]
pub struct CourseCache {
    maps: SurfaceMaps,
    shared: std::sync::Arc<Vec<StandardMaterial>>,
    first: Option<ReadyCourse>,
    staged_tracks: HashMap<usize, crate::ride::Track>,
    previews: HashMap<usize, bevy::tasks::Task<PreparedRails>>,
    // Keep one paint scheme per preset. Never reuse an edited rail.
    rails: HashMap<usize, (usize, crate::rails::Rails)>,
    pending: HashMap<usize, bevy::tasks::Task<std::io::Result<CourseFile>>>,
}

impl CourseCache {
    fn next_ready(&self, day: &crate::day::Day) -> Option<usize> {
        (1..=day.level().min(5) as usize).find(|level| {
            day.coins >= day.quote(*level)
                && self
                    .previews
                    .get(level)
                    .is_some_and(|job| job.is_finished())
                && (if *level == 1 {
                    self.first.is_some()
                } else {
                    self.pending.get(level).is_some_and(|job| job.is_finished())
                })
        })
    }

    fn spawn_preset(
        &mut self,
        level: usize,
        visibility: Visibility,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) {
        let start = std::time::Instant::now();
        let (textures, geometry) = self.take(level, images);
        load_geometry(
            start,
            &format!("data/park{level}.bin"),
            Geometry::Course(geometry.into_iter()),
            textures,
            Layer::Primary(level, visibility),
            commands,
            meshes,
            materials,
            images,
        );
    }

    // Course 1 owns the shared texture table, even when loading a save
    // on another preset or a custom track with a second coaster.
    fn prepare(&mut self, images: &mut Assets<Image>) {
        let file = CourseFile::read(1, &[]).expect("Run ./prepare.sh");
        let ready = self.upload(file, images);
        // Slot 0 is an untextured fallback, not in the linked table.
        self.shared = std::sync::Arc::new(ready.0[1..].to_vec());
        self.first = Some(ready);
        for other in 2..=5 {
            let shared = self.shared.clone();
            let job = bevy::tasks::AsyncComputeTaskPool::get()
                .spawn(async move { CourseFile::read(other, &shared) });
            self.pending.insert(other, job);
        }
    }

    fn take(&mut self, level: usize, images: &mut Assets<Image>) -> ReadyCourse {
        // A custom course can be the first one loaded.
        if self.first.is_none() && self.pending.is_empty() {
            self.prepare(images);
        }
        if level == 1 {
            return self.first.take().unwrap();
        }
        let file =
            bevy::tasks::block_on(self.pending.remove(&level).unwrap()).expect("Run ./prepare.sh");
        self.upload(file, images)
    }

    fn upload(&mut self, file: CourseFile, images: &mut Assets<Image>) -> ReadyCourse {
        let mut textures = vec![StandardMaterial::default()];
        for entry in file.table {
            textures.push(match entry {
                CourseMaterial::Shared(mat) => mat,
                CourseMaterial::Packed(bytes) => self.maps.get(&bytes, images),
            });
        }
        (textures, file.geometry)
    }
}

pub fn change_track(
    mut courses: ResMut<CourseCache>,
    day: Res<crate::day::Day>,
    mut track: ResMut<crate::ride::Track>,
    rails: Query<Entity, With<Rails>>,
    mut chunks: Query<(&PrefabChunk, &mut Visibility)>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut current: Local<Option<(usize, usize, Option<crate::course::Plan>)>>,
    mut stable_frames: Local<u8>,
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
        // Only stage purchasable presets on the course selection page.
        // Do not move the cost of creating render assets into a ride or edit.
        if design.is_some()
            || day.editor.is_some()
            || day.phase != crate::day::Phase::Management
            || day.office.page != 6
            || day.office.sound.open
        {
            *stable_frames = 0;
        } else {
            *stable_frames += 1;
            if *stable_frames == 8 {
                *stable_frames = 0;
                if let Some(other) = courses.next_ready(&day) {
                    let preview = bevy::tasks::block_on(courses.previews.remove(&other).unwrap());
                    let rails = crate::rails::upload(
                        preview.sections,
                        preview.theme,
                        &mut meshes,
                        &mut materials,
                        &mut images,
                    );
                    courses.rails.insert(other, (preview.theme, rails));
                    courses.staged_tracks.insert(other, preview.track);
                    courses.spawn_preset(
                        other,
                        Visibility::Hidden,
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        &mut images,
                    );
                }
            }
        }
        return;
    }
    *stable_frames = 0;
    // Only immutable baked chunks are retained. The editable course and
    // painted running rails are rebuilt from the current design and theme.
    // Generate inactive presets off the render path. Never reuse the
    // baked track after editing, or its vertex paint after a theme change.
    let mut prepared = None;
    if design.is_none() {
        if courses.rails.is_empty() {
            for other in (1..=5).filter(|&i| i != level) {
                courses.previews.insert(
                    other,
                    bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
                        let track = crate::ride::Track::load(other);
                        let sections = crate::rails::sections(&track, theme);
                        PreparedRails {
                            track,
                            theme,
                            sections,
                        }
                    }),
                );
            }
        }
        let was_custom = current.as_ref().is_some_and(|(_, _, plan)| plan.is_some());
        let next = if let Some(staged) = courses.staged_tracks.remove(&level) {
            Some(staged)
        } else if let Some(job) = courses.previews.remove(&level) {
            let ready = bevy::tasks::block_on(job);
            if theme == ready.theme {
                prepared = Some(ready.sections);
            }
            Some(ready.track)
        } else if track.level != level || was_custom {
            Some(crate::ride::Track::load(level))
        } else {
            None
        };
        if let Some(next) = next {
            let old = std::mem::replace(&mut *track, next);
            // Only retain tracks that were actually installed as presets.
            if current.is_some() && !was_custom && old.level != level {
                courses.staged_tracks.insert(old.level, old);
            }
        }
    }
    let mut cached = false;
    for (chunk, mut visibility) in &mut chunks {
        let active = design.is_none() && chunk.0 == level;
        cached |= active;
        visibility.set_if_neq(if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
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
        if !cached {
            courses.spawn_preset(
                level,
                Visibility::Inherited,
                &mut commands,
                &mut meshes,
                &mut materials,
                &mut images,
            );
        }
    }
    let running = if design.is_none()
        && let Some((paint, cached)) = courses.rails.get(&level)
        && *paint == theme
    {
        cached.clone()
    } else {
        let running = crate::rails::upload(
            prepared.unwrap_or_else(|| crate::rails::sections(&track, theme)),
            theme,
            &mut meshes,
            &mut materials,
            &mut images,
        );
        if design.is_none() {
            courses.rails.insert(level, (theme, running.clone()));
        }
        running
    };
    for mesh in running.sections {
        commands.spawn((Rails, mesh, running.paint.clone()));
    }
    for e in &rails {
        commands.entity(e).despawn();
    }
    *current = Some((level, theme, design.cloned()));
}
fn chunk_m() -> f32 {
    std::env::var("COASTER_CHUNK")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(16.)
}
pub enum Layer {
    Decor,
    Park,
    Primary(usize, Visibility),
    Station,
    Secondary,
}
pub fn load(
    courses: &mut CourseCache,
    path: &str,
    layer: Layer,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let start = std::time::Instant::now();
    load_geometry(
        start,
        path,
        baked(path, &mut courses.maps),
        vec![StandardMaterial::default()],
        layer,
        commands,
        meshes,
        materials,
        images,
    );
}

// Use the primary course decoder for both CV03 and linked CV04 presets.
// Do not consume pending primary jobs or reuse primary entities here.
pub fn load_secondary(
    level: usize,
    courses: &mut CourseCache,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let start = std::time::Instant::now();
    if courses.shared.is_empty() {
        courses.prepare(images);
    }
    let file = CourseFile::read(level, &courses.shared).expect("Run ./prepare.sh");
    let (textures, geometry) = courses.upload(file, images);
    load_geometry(
        start,
        &format!("data/park{level}.bin"),
        Geometry::Course(geometry.into_iter()),
        textures,
        Layer::Secondary,
        commands,
        meshes,
        materials,
        images,
    );
}

fn load_geometry(
    start: std::time::Instant,
    path: &str,
    mut source: Geometry,
    mut textures: Vec<StandardMaterial>,
    layer: Layer,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let mut cache = HashMap::new();
    let mut flat_cache: HashMap<(usize, u32), Handle<StandardMaterial>> = HashMap::new();
    let mut count = 0;
    let mut library = crate::decor::Library::default();
    // Merge only matching materials within a spatial chunk.
    let mut merged: HashMap<
        (usize, u32, i32, i32),
        (Handle<StandardMaterial>, Handle<StandardMaterial>, RawMesh),
    > = HashMap::new();
    let mut triangles = 0usize;
    loop {
        let Surface {
            part,
            id,
            flags: surface,
            mesh: mut raw,
        } = match &mut source {
            Geometry::Course(iter) => match iter.next() {
                Some(surface) => surface,
                None => break,
            },
            Geometry::Baked(src, maps) => match src.int() {
                0 => {
                    assert!(
                        std::io::BufRead::fill_buf(&mut src.input)
                            .unwrap()
                            .is_empty()
                    );
                    break;
                }
                1 => {
                    let (record, _) = src.material_record();
                    textures.push(maps.get(record, images));
                    continue;
                }
                2 => {
                    let part = src.int() as usize;
                    let id = src.int() as usize;
                    let flags = src.int();
                    let mapped = textures[id].normal_map_texture.is_some();
                    let mesh = Reader(src.mesh_record(mapped)).mesh(mapped);
                    Surface {
                        part,
                        id,
                        flags,
                        mesh,
                    }
                }
                tag => panic!("unknown record {tag}"),
            },
        };
        let lamp = (surface >> 16).checked_sub(1);
        let surface = surface & 0xffff;
        if lamp.is_some() {
            raw.colors.fill([1.; 4]);
            for (uv, normal) in raw.uvs.iter_mut().zip(&raw.normals) {
                *uv = crate::lamps::lens_uv(*normal);
            }
        }
        let (mask, roughness, metallic) = surface_properties(surface);
        let mat = cache.entry((id, surface)).or_insert_with(|| {
            materials.add(StandardMaterial {
                perceptual_roughness: roughness,
                metallic,
                // Back-face cull opaque single-sided surfaces;
                // cutout/double-sided foliage keeps both faces.
                cull_mode: if mask || surface & (1 << 11) != 0 {
                    None
                } else {
                    Some(bevy::render::render_resource::Face::Back)
                },
                double_sided: surface & (1 << 11) != 0,
                alpha_mode: if surface & (1 << 11) != 0 {
                    AlphaMode::Mask(0.42)
                } else if mask {
                    AlphaMode::Mask(0.5)
                } else {
                    AlphaMode::Opaque
                },
                ..textures[id].clone()
            })
        });
        let flat = flat_cache
            .entry((id, surface))
            .or_insert_with(|| {
                let mut m = materials.get(&mat.clone()).unwrap().clone();
                m.normal_map_texture = None;
                m.occlusion_texture = None;
                m.metallic_roughness_texture = None;
                // Unlit: baked vertex colors already carry most shading,
                // and skipping PBR lighting is the single biggest
                // fragment saving at Eco/Low.
                m.unlit = true;
                m.fog_enabled = false;
                materials.add(m)
            })
            .clone();
        if matches!(layer, Layer::Decor) {
            triangles += raw.indices.len() / 3;
            library.0[part].push((meshes.add(raw.into_mesh()), mat.clone()));
            count += 1;
            continue;
        }
        if part >= 100 {
            continue;
        }
        if surface & (1 << 11) != 0 {
            cup_canopy(&mut raw);
            shade_canopy(&mut raw);
        } else if part == 0 && matches!(layer, Layer::Park) && surface == 29 << 1 && id != 0 {
            shade_lawn(&mut raw);
        } else if part == 0 && matches!(layer, Layer::Park) && surface == 44 && id != 0 {
            skyline_finish(&mut raw);
        } else if matches!(layer, Layer::Park | Layer::Station)
            && part != 0
            && surface == 21 << 1
            && id != 0
        {
            round_rails(&mut raw);
        }
        triangles += raw.indices.len() / 3;
        if part == 0 && matches!(layer, Layer::Park | Layer::Primary(..)) {
            let c = raw.center();
            let key = (
                id,
                surface,
                (c.x / chunk_m()).floor() as i32,
                (c.z / chunk_m()).floor() as i32,
            );
            match merged.entry(key) {
                std::collections::hash_map::Entry::Occupied(mut e) => {
                    e.get_mut().2.append(raw);
                }
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert((mat.clone(), flat.clone(), raw));
                }
            }
            count += 1;
            continue;
        }
        if part == 90 && matches!(layer, Layer::Park)
            && let Some(arch) = split_arch(&mut raw)
        {
            let bounds = bevy::camera::primitives::Aabb::from_min_max(arch.lo, arch.hi);
            commands.spawn((
                DropArch,
                crate::decor::Ruins(0),
                Mesh3d(meshes.add(arch.into_mesh())),
                MeshMaterial3d(mat.clone()),
                FlatMaterial(mat.clone(), flat.clone()),
                bounds,
            ));
            if raw.indices.is_empty() {
                continue;
            }
        }
        let (lo, hi, diag) = (raw.lo, raw.hi, raw.diag());
        let mesh = raw.into_mesh();
        // Meshes are RENDER_WORLD-only, so Bevy cannot derive an
        // Aabb from CPU data; without one frustum culling and
        // VisibilityRange have nothing to test against and every
        // mesh draws every frame. Supply it from the baked bounds.
        let mut entity = commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(mat.clone()),
            FlatMaterial(mat.clone(), flat.clone()),
            bevy::camera::primitives::Aabb::from_min_max(lo, hi),
        ));
        if let Some(index) = lamp {
            entity
                .remove::<FlatMaterial>()
                .insert(crate::lamps::Lamp(index as usize));
        }
        // Distance culling by mesh size: small props are invisible
        // long before the camera far plane, and the baked park is
        // ~3.5M triangles across ~1300 meshes, so dropping far
        // small meshes is the biggest cheap win on weak GPUs.
        let end = if diag < 2. {
            30.
        } else if diag < 6. {
            55.
        } else if diag < 16. {
            90.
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
        if diag < 3. {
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
        if let Layer::Primary(level, visibility) = layer {
            entity.insert((PrefabChunk(level), visibility));
        }
        count += 1;
    }
    assert!(count > 0);
    // Track only foliage. Asset IDs do not keep unloaded models alive.
    let leaves: Vec<_> = cache
        .iter()
        .filter(|((_, surface), _)| surface & (1 << 11) != 0)
        .map(|(_, handle)| handle.id())
        .collect();
    if !leaves.is_empty() {
        commands.queue(move |world: &mut World| {
            world.init_resource::<Foliage>();
            world.resource_mut::<Foliage>().0.extend(leaves);
        });
    }
    let decoded = start.elapsed();

    // Both shadow ranges share one mesh, one upload and the same silhouette.
    let split = matches!(layer, Layer::Park);
    let ready = bevy::tasks::ComputeTaskPool::get().scope(|scope| {
        for (mat, flat, raw) in merged.into_values() {
            scope.spawn(async move {
                let (origin, parts) = if split {
                    raw.spatial_parts()
                } else {
                    (None, vec![raw])
                };
                parts
                    .into_iter()
                    .map(|part| {
                        (
                            mat.clone(),
                            flat.clone(),
                            origin,
                            part.lo,
                            part.hi,
                            if origin.is_some() {
                                // spatial_parts already remaps only referenced vertices.
                                let count = part.positions.len();
                                part.upload_mesh(count)
                            } else {
                                part.into_mesh()
                            },
                        )
                    })
                    .collect::<Vec<_>>()
            });
        }
    });
    let chunks = ready.iter().map(Vec::len).sum::<usize>();
    for (mat, flat, origin, lo, hi, mesh) in ready.into_iter().flatten() {
        let handle = meshes.add(mesh);
        for (range, shadow) in [(0. ..14., true), (14. ..150., false)] {
            let mut entity = commands.spawn((
                Mesh3d(handle.clone()),
                Transform::from_translation(origin.unwrap_or_default()),
                MeshMaterial3d(mat.clone()),
                FlatMaterial(mat.clone(), flat.clone()),
                bevy::camera::primitives::Aabb::from_min_max(lo, hi),
                bevy::camera::visibility::VisibilityRange {
                    start_margin: range.start..range.start,
                    end_margin: range.end..range.end,
                    use_aabb: origin.is_none(),
                },
            ));
            if !shadow {
                entity.insert(bevy::light::NotShadowCaster);
            }
            if let Layer::Primary(level, visibility) = layer {
                entity.insert((PrefabChunk(level), visibility));
            }
        }
    }
    if matches!(layer, Layer::Decor) {
        commands.insert_resource(library);
    }
    if std::env::var_os("COASTER_PROFILE").is_some() {
        println!(
            "PARK {path} decode_merge={decoded:?} total={:?}",
            start.elapsed()
        );
    }
    println!("SURFACES {count} chunks={chunks} triangles={triangles}");
}

// Bake variation once in world space. Near and far foliage share the
// same palette instead of changing colour on a distance transition.
// The park lawn and small turf islands share a repeating grass scan.
// Anchor broad variations to world coordinates so they cross tile borders.
fn turf(x: f32, z: f32) -> [f32; 4] {
    let patch = (0.19 * x + (0.29 * z).sin()).sin() * (0.13 * z - 0.07 * x).cos();
    let mottling = (0.42 * x - 0.23 * z).cos() * (0.32 * z + 0.28 * x).sin();
    let dry = 0.55 * patch + 0.45 * mottling;
    [0.45 + 0.15 * dry, 0.68 + 0.11 * dry, 0.32 + 0.035 * dry, 1.]
}

fn shade_lawn(raw: &mut RawMesh) {
    // Match the two grass tints exported by _ground_mat, not texture IDs.
    for (&[x, y, z], color) in raw.positions.iter().zip(&mut raw.colors) {
        if y.abs() < 0.2 && color.map(|v| (v * 255.).round() as u8) == [163, 232, 114, 255] {
            *color = turf(x, z);
        }
    }
    if raw.hi.x - raw.lo.x < 550. || raw.hi.z - raw.lo.z < 470. {
        return;
    }
    // Subdivide only the upward-facing lawn. Retain sides, bottom,
    // tangent handedness and the original UV scale.
    let corners: Vec<_> = (0..raw.positions.len())
        .filter(|&i| {
            let [x, y, z] = raw.positions[i];
            x.abs() == 280.
                && (z + 20.).abs() == 240.
                && (y + 0.01).abs() < 0.001
                && raw.normals[i][1] > 0.99
        })
        .collect();
    if corners.len() != 4 {
        return;
    }
    let keep: Vec<_> = raw
        .indices
        .chunks_exact(3)
        .filter(|tri| !tri.iter().all(|&v| corners.contains(&(v as usize))))
        .flatten()
        .copied()
        .collect();
    if keep.len() + 6 != raw.indices.len() {
        return;
    }
    raw.indices = keep;
    let base = raw.positions.len() as u32;
    let source = corners[0];
    let [x0, y, z0] = raw.positions[source];
    let [u, v] = raw.uvs[source];
    // Concentrate vertices around the walkable park. The sparse perimeter
    // stays inside the same static batch instead of introducing extra draws.
    const CELLS: u32 = 164;
    const STRIDE: u32 = CELLS + 1;
    let axis = |i: u32| {
        let t = 2. * i as f32 / CELLS as f32 - 1.;
        t * (0.38 + 0.62 * t.powi(4))
    };
    for row in 0..=CELLS {
        let z = 240. * axis(row) - 20.;
        for col in 0..=CELLS {
            let x = 280. * axis(col);
            let rise = meadow_height(x, z);
            let dx = meadow_height(x + 0.5, z) - meadow_height(x - 0.5, z);
            let dz = meadow_height(x, z + 0.5) - meadow_height(x, z - 0.5);
            let normal = Vec3::new(-dx, 1., -dz).normalize();
            raw.positions.push([x, y + rise, z]);
            raw.hi.y = raw.hi.y.max(y + rise);
            raw.normals.push(normal.into());
            raw.uvs.push([x * (u / x0), z * (v / z0)]);
            // Sheltered low areas retain deeper green. Exposed slopes
            // dry to a warmer tone, continuous across adjacent cells.
            let mut color = turf(x, z);
            let dry = (rise - 0.27) * 1.25 * (rise * 10.).min(1.);
            color[0] *= 1. + dry;
            color[1] *= 1. + dry * 0.42;
            color[2] *= 1. - dry * 0.28;
            raw.colors.push(color);
            if let Some(t) = &mut raw.tangents {
                let old = Vec4::from(t[source]);
                let tangent = old.truncate();
                t.push(
                    (tangent - normal * tangent.dot(normal))
                        .normalize_or_zero()
                        .extend(old.w)
                        .into(),
                );
            }
            if row < CELLS && col < CELLS {
                let i = base + row * STRIDE + col;
                let next = i + STRIDE;
                raw.indices.extend([i, next, i + 1, i + 1, next, next + 1]);
            }
        }
    }
}

fn shade_canopy(raw: &mut RawMesh) {
    for ((pos, normal), color) in raw
        .positions
        .iter()
        .zip(&mut raw.normals)
        .zip(&mut raw.colors)
    {
        let [x, y, z] = *pos;
        let patch = (x * 0.72 + z * 0.41).sin() * (z * 0.89 - x * 0.32).cos();
        let exposure = (y * 0.13 + patch * 0.17).clamp(0., 1.);
        let filter = Vec3::new(0.68, 0.82, 0.84).lerp(Vec3::new(1.19, 1.07, 0.91), exposure);
        for ch in 0..3 {
            color[ch] = (color[ch] * filter[ch]).min(1.);
        }
        // Tilt the card normals toward the sky to soften hard planar seams.
        let n = Vec3::from(*normal);
        *normal = (n + Vec3::Y * 0.32 * n.y.signum())
            .normalize_or_zero()
            .to_array();
    }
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

#[test]
fn switching_presets_reuses_chunks_and_restores_track_after_editing() {
    use crate::{course::Plan, day::Day, ride::Track};
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Day>()
        .init_resource::<CourseCache>()
        .init_resource::<Track>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_systems(Update, change_track);

    let mut seen = HashMap::new();
    let mut first_images = None;
    for level in [3, 2, 1, 4, 5, 1, 0, 1] {
        {
            let mut day = app.world_mut().resource_mut::<Day>();
            day.office.prefab = level.max(1);
            day.office.custom = (level == 0).then(|| Plan::preset(3));
        }
        app.update();
        let world = app.world_mut();
        // Presets 3 and 2 use the same texture records.
        let images = world.resource::<Assets<Image>>().len();
        if first_images.is_none() {
            assert!(images > 0);
            first_images = Some(images);
        } else if level == 2 {
            assert_eq!(Some(images), first_images);
        }
        let mut active = Vec::new();
        for (chunk, visibility, mesh) in world
            .query::<(&PrefabChunk, &Visibility, &Mesh3d)>()
            .iter(world)
        {
            assert_eq!(*visibility != Visibility::Hidden, chunk.0 == level);
            if chunk.0 == level {
                active.push(mesh.0.id());
            }
        }
        if level != 0 {
            assert!(!active.is_empty());
            let rails = world
                .query_filtered::<&Mesh3d, With<Rails>>()
                .iter(world)
                .map(|rail| rail.0.id())
                .collect::<Vec<_>>();
            assert!(rails.len() > 1);
            active.extend(rails);
            active.sort_unstable();
            if let Some(previous) = seen.insert(level, active.clone()) {
                assert_eq!(active, previous);
            }
            assert_eq!(world.resource::<Track>().length, Track::load(level).length);
        }
    }
    // Once all five presets have been visited, repeated purchases must
    // not allocate more meshes, textures or materials.
    let counts = |world: &World| {
        (
            world.resource::<Assets<Mesh>>().len(),
            world.resource::<Assets<Image>>().len(),
            world.resource::<Assets<StandardMaterial>>().len(),
        )
    };
    let warmed = counts(app.world());
    for level in (1..=5).cycle().skip(1).take(100) {
        app.world_mut().resource_mut::<Day>().office.prefab = level;
        app.update();
        assert_eq!(counts(app.world()), warmed);
        assert_eq!(app.world().resource::<Track>().level, level);
    }
}

#[test]
fn compaction_preserves_indexed_attributes() {
    for mapped in [false, true] {
        let a = (0..6).map(|i| [i as f32; 3]).collect::<Vec<_>>();
        let b = (0..6).map(|i| [i as f32; 4]).collect::<Vec<_>>();
        let mut raw = RawMesh {
            positions: a.clone(),
            normals: a.clone(),
            colors: b.clone(),
            tangents: mapped.then(|| b.clone()),
            uvs: (0..6).map(|i| [i as f32; 2]).collect(),
            indices: vec![4, 1, 3, 3, 1, 4],
            lo: Vec3::ZERO,
            hi: Vec3::splat(5.),
        };
        raw.compact();
        assert_eq!(raw.indices, [2, 0, 1, 1, 0, 2]);
        assert_eq!(raw.positions.len(), 3);
        for (dst, src) in [1, 3, 4].into_iter().enumerate() {
            assert_eq!(raw.positions[dst], a[src]);
            assert_eq!(raw.normals[dst], a[src]);
            assert_eq!(raw.uvs[dst], [src as f32; 2]);
            assert_eq!(raw.colors[dst], b[src]);
            assert_eq!(
                raw.tangents.as_ref().map(|t| t[dst]),
                mapped.then_some(b[src])
            );
        }
    }
}

#[test]
fn material_sharing_checks_every_map_and_mip() {
    let mut bytes = Vec::new();
    for _ in 0..3 {
        for value in [2u32, 2, 2] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend([42u8; 20]);
        if bytes.len() == 32 {
            bytes.extend(3u32.to_le_bytes());
        }
    }
    let mut maps = SurfaceMaps::default();
    let mut images = Assets::<Image>::default();
    let mut src = Reader(&bytes);
    let (record, mapped) = src.material_record();
    assert!(mapped && src.0.is_empty());
    let first = maps.get(record, &mut images);
    let second = maps.get(record, &mut images);
    assert_eq!(first.normal_map_texture, second.normal_map_texture);
    assert_eq!(images.len(), 3);
    *bytes.last_mut().unwrap() ^= 1;
    let changed = maps.get(&bytes, &mut images);
    assert_ne!(first.occlusion_texture, changed.occlusion_texture);
}

#[test]
fn repeated_faces_keep_seams_and_reverse_winding() {
    let mut ids = vec![0, 1, 2, 1, 2, 0, 2, 0, 1, 0, 2, 1, 3, 1, 2, 1, 1, 2];
    unique_faces(&mut ids);
    assert_eq!(ids, [0, 1, 2, 0, 2, 1, 3, 1, 2]);
}

#[test]
fn thin_platform_and_uv_seam_survive_decode() {
    let mut data = Vec::new();
    for value in [6u32, 6] {
        data.extend(value.to_le_bytes());
    }
    for v in [
        [0f32, 0., 0.],
        [1., 0., 0.],
        [0., 0., 1.],
        [0., 0., 0.],
        [0., 0.03, 0.],
        [1., 0., 0.],
    ] {
        for f in v {
            data.extend(f.to_le_bytes());
        }
    }
    data.extend([0, 127, 0].repeat(3));
    data.extend([0, 0, 127].repeat(3));
    for f in [0f32, 0., 1., 0., 0., 1., 6., 2., 6., 3., 7., 2.] {
        data.extend(f.to_le_bytes());
    }
    data.extend([255; 24]);
    for i in [0u32, 2, 1, 3, 5, 4] {
        data.extend(i.to_le_bytes());
    }
    let mesh = Reader(&data).mesh(false);
    assert_eq!(mesh.positions.len(), 6);
    assert_eq!(mesh.positions[4][1], 0.03);
    assert_eq!(mesh.uvs[3], [6., 2.]);
    assert_ne!(mesh.normals[0], mesh.normals[3]);
    assert_eq!(mesh.indices, [0, 2, 1, 3, 5, 4]);
}

#[test]
fn static_parts_keep_crossing_faces_seams_and_shadow_origin() {
    // The first two faces have a shared edge and different UVs at the same position.
    let positions = vec![
        [0., 0., 0.],
        [2., 1., 0.],
        [0., 0., 2.],
        [0., 0., 0.],
        [18., 0., 0.],
        [20., 0., 2.],
    ];
    let faces = [0, 1, 2, 3, 2, 1, 1, 4, 5];
    let raw = RawMesh {
        normals: positions.clone(),
        uvs: (0..6).map(|i| [i as f32; 2]).collect(),
        colors: (0..6).map(|i| [i as f32; 4]).collect(),
        tangents: Some((0..6).map(|i| [i as f32; 4]).collect()),
        positions: positions.clone(),
        indices: faces.repeat(2000),
        lo: Vec3::ZERO,
        hi: Vec3::new(20., 1., 2.),
    };
    let (origin, parts) = raw.spatial_parts();
    let origin = origin.unwrap();
    assert_eq!(origin, Vec3::new(10., 0.5, 1.));
    assert_eq!(parts.len(), 2);
    let mut counts = [0; 3];
    for part in parts {
        for tri in part.indices.chunks_exact(3) {
            let ids = tri
                .iter()
                .map(|&i| part.uvs[i as usize][0] as u32)
                .collect::<Vec<_>>();
            counts[faces.chunks_exact(3).position(|f| f == ids).unwrap()] += 1;
            for (&index, id) in tri.iter().zip(ids) {
                let i = index as usize;
                let p = Vec3::from(part.positions[i]);
                assert!(p.cmpge(part.lo).all() && p.cmple(part.hi).all());
                assert_eq!((origin + p).to_array(), positions[id as usize]);
                assert_eq!(part.normals[i], positions[id as usize]);
                assert_eq!(part.colors[i], [id as f32; 4]);
                assert_eq!(part.tangents.as_ref().unwrap()[i], [id as f32; 4]);
            }
        }
    }
    assert_eq!(counts, [2000; 3]);
}

#[test]
fn station_view_culls_more_static_triangles() {
    use bevy::camera::{CameraProjection, primitives::Aabb};
    let camera = GlobalTransform::from(crate::walk::Walker::default().view());
    let projection = PerspectiveProjection {
        fov: 72f32.to_radians(),
        aspect_ratio: 1280. / 720.,
        near: 0.05,
        far: 700.,
        ..default()
    };
    let frustum = projection.compute_frustum(&camera);
    let visible = |raw: &RawMesh, origin: Vec3| {
        if frustum.intersects_obb_identity(&Aabb::from_min_max(raw.lo + origin, raw.hi + origin)) {
            raw.indices.len() / 3
        } else {
            0
        }
    };
    let bytes = fs::read("data/park.bin").unwrap();
    let mut src = Reader(&bytes);
    assert_eq!(src.bytes(4), b"CV03");
    let mut mapped = vec![false];
    let mut found_lawn = false;
    let mut groups = HashMap::<_, RawMesh>::new();
    loop {
        match src.int() {
            0 => break,
            1 => mapped.push(src.material_record().1),
            2 => {
                let (part, id, flags) = (src.int(), src.int() as usize, src.int());
                let mut raw = src.mesh(mapped[id]);
                if part == 0 && flags == 29 << 1 && id != 0 {
                    let vertices = raw.positions.len();
                    shade_lawn(&mut raw);
                    if raw.positions.len() > vertices {
                        found_lawn = true;
                        assert_eq!(raw.positions.len(), raw.uvs.len());
                        assert_eq!(raw.positions.len(), raw.colors.len());
                        assert_eq!(raw.positions.len(), raw.normals.len());
                        for i in vertices..raw.positions.len() {
                            let [x, _, z] = raw.positions[i];
                            let [u, v] = raw.uvs[i];
                            assert!((x / 1.8 - u).abs() < 0.001);
                            assert!((z / 1.8 - v).abs() < 0.001);
                        }
                    }
                }
                if part != 0 {
                    continue;
                }
                let c = (raw.center() / chunk_m()).floor().as_ivec3();
                match groups.entry((id, flags, c.x, c.z)) {
                    std::collections::hash_map::Entry::Occupied(mut e) => e.get_mut().append(raw),
                    std::collections::hash_map::Entry::Vacant(e) => {
                        e.insert(raw);
                    }
                }
            }
            _ => panic!("invalid static park"),
        }
    }
    assert!(found_lawn);
    let (mut before, mut after, mut chunks) = (0, 0, 0);
    let original = groups.len();
    for raw in groups.into_values() {
        before += visible(&raw, Vec3::ZERO);
        let n = raw.indices.len();
        let (origin, parts) = raw.spatial_parts();
        assert_eq!(parts.iter().map(|p| p.indices.len()).sum::<usize>(), n);
        chunks += parts.len();
        for part in parts {
            if origin.is_some() {
                let mut used = vec![false; part.positions.len()];
                for &index in &part.indices {
                    used[index as usize] = true;
                }
                assert!(used.into_iter().all(|v| v));
            }
            after += visible(&part, origin.unwrap_or_default());
        }
    }
    println!("station frustum {before} -> {after}, static chunks {original} -> {chunks}");
    assert!(after > 0 && after < before);
}

#[test]
fn baked_cross_ties_and_spine_follow_each_preset() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let mut cache = CourseCache::default();
    cache.prepare(&mut Assets::default());
    for level in 1..=5 {
        let file = CourseFile::read(level, &cache.shared).unwrap();
        let track = crate::ride::Track::load(level);
        // Test the exported hardware separately from the procedural tubes.
        // Headless MultiMesh readback used to stack every tie at the origin.
        for i in 0..128 {
            let s = track.length * i as f32 / 128.;
            let frame = track.pose(s);
            for x in [-0.52, 0., 0.52] {
                let center =
                    frame.transform_point(Vec3::new(x, if x == 0. { -0.13 } else { 0.03 }, 0.));
                let radius = if x == 0. { 0.36 } else { 0.48 };
                assert!(
                    file.geometry.iter().any(|part| {
                        part.mesh.positions.iter().any(|&v| {
                            center.distance_squared(Vec3::from_array(v)) < radius * radius
                        })
                    }),
                    "missing track hardware on preset {level}, {s}m, lateral {x}m"
                );
            }
        }
    }
}

#[test]
fn secondary_presets_resolve_shared_maps_without_consuming_primary_jobs() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let mut cache = CourseCache::default();
    let mut images = Assets::default();
    cache.prepare(&mut images);
    for level in 1..=5 {
        let file = CourseFile::read(level, &cache.shared).unwrap();
        let (textures, parts) = cache.upload(file, &mut images);
        assert!(!parts.is_empty());
        for part in parts {
            assert_eq!(
                part.mesh.tangents.is_some(),
                textures[part.id].normal_map_texture.is_some()
            );
        }
        let count = images.len();
        let (primary, _) = cache.take(level, &mut images);
        assert_eq!(images.len(), count);
        assert_eq!(textures.len(), primary.len());
        for (a, b) in textures.iter().zip(primary) {
            assert_eq!(a.base_color_texture, b.base_color_texture);
            assert_eq!(a.normal_map_texture, b.normal_map_texture);
            assert_eq!(a.occlusion_texture, b.occlusion_texture);
        }
    }
}

#[test]
fn staged_course_stays_hidden_and_switch_reuses_assets() {
    use crate::{day::Day, ride::Track};
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Day>()
        .init_resource::<CourseCache>()
        .init_resource::<Track>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_systems(Update, change_track);
    app.update();
    {
        let mut day = app.world_mut().resource_mut::<Day>();
        day.add_rep(100., false);
        day.coins = 1_500_000;
        day.office.page = 6;
        day.phase = crate::day::Phase::Open;
    }
    for _ in 0..12 {
        app.update();
    }
    assert!(
        app.world()
            .resource::<CourseCache>()
            .staged_tracks
            .is_empty()
    );
    app.world_mut().resource_mut::<Day>().phase = crate::day::Phase::Management;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while !app
        .world()
        .resource::<CourseCache>()
        .staged_tracks
        .contains_key(&2)
    {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(1));
        app.update();
    }
    let world = app.world_mut();
    let mut hidden = 0;
    for (chunk, v) in world.query::<(&PrefabChunk, &Visibility)>().iter(world) {
        assert!(chunk.0 <= 2);
        if chunk.0 == 2 {
            hidden += 1;
            assert_eq!(*v, Visibility::Hidden);
        }
    }
    assert!(hidden > 0);
    assert_eq!(world.resource::<Track>().level, 1);
    let sizes = |w: &World| {
        (
            w.resource::<Assets<Mesh>>().len(),
            w.resource::<Assets<Image>>().len(),
            w.resource::<Assets<StandardMaterial>>().len(),
        )
    };
    let before = sizes(world);
    for level in [2, 1, 2] {
        app.world_mut().resource_mut::<Day>().replace_track(level);
        app.update();
        let world = app.world_mut();
        assert_eq!(sizes(world), before);
        assert_eq!(world.resource::<Track>().level, level);
        for (chunk, v) in world.query::<(&PrefabChunk, &Visibility)>().iter(world) {
            assert_eq!(*v == Visibility::Inherited, chunk.0 == level);
        }
    }
}

#[test]
fn packed_streams_keep_unaligned_values_and_cursor() {
    let mut bytes = vec![99];
    for f in [-1.25f32, 0., 3.5, 4.] {
        bytes.extend_from_slice(&f.to_le_bytes());
    }
    bytes.extend_from_slice(&[129, 0, 127, 42]);
    let mut r = Reader(&bytes[1..]);
    assert!(r.vectors::<3>(0).is_empty());
    assert_eq!(r.vectors::<2>(2), [[-1.25, 0.], [3.5, 4.]]);
    assert_eq!(r.signed::<3>(1), [[-1., 0., 1.]]);
    assert_eq!(r.0, &[42]);
}

#[derive(Resource, Default)]
pub struct Foliage(Vec<AssetId<StandardMaterial>>);

fn leaf_alpha(msaa: Msaa) -> AlphaMode {
    if msaa == Msaa::Off {
        AlphaMode::Mask(0.42)
    } else {
        AlphaMode::AlphaToCoverage
    }
}

pub fn smooth_leaves(
    leaves: Option<ResMut<Foliage>>,
    camera: Single<&Msaa, With<Camera3d>>,
    mut applied: Local<Option<Msaa>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(mut leaves) = leaves else { return };
    if *applied == Some(**camera) && !leaves.is_changed() {
        return;
    }
    *applied = Some(**camera);
    let mode = leaf_alpha(**camera);
    leaves.0.retain(|id| {
        let Some(mat) = materials.get(*id) else {
            return false;
        };
        if mat.alpha_mode != mode {
            materials.get_mut(*id).unwrap().alpha_mode = mode;
        }
        true
    });
}

#[test]
fn coverage_requires_multisampling() {
    assert_eq!(leaf_alpha(Msaa::Off), AlphaMode::Mask(0.42));
    assert_eq!(leaf_alpha(Msaa::Sample4), AlphaMode::AlphaToCoverage);
}

#[test]
fn coverage_tracks_live_camera_and_late_foliage_without_touching_other_masks() {
    let mut app = App::new();
    app.init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Foliage>()
        .add_systems(Update, smooth_leaves);
    let camera = app
        .world_mut()
        .spawn((Camera3d::default(), Msaa::Sample4))
        .id();
    let mask = || StandardMaterial {
        alpha_mode: AlphaMode::Mask(0.42),
        ..default()
    };
    let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
    let leaf = materials.add(mask());
    let other = materials.add(mask());
    let mode = |app: &App, handle: &Handle<StandardMaterial>| {
        app.world()
            .resource::<Assets<StandardMaterial>>()
            .get(handle)
            .unwrap()
            .alpha_mode
    };
    app.update();
    app.world_mut().resource_mut::<Foliage>().0.push(leaf.id());
    app.update();
    assert_eq!(mode(&app, &leaf), AlphaMode::AlphaToCoverage);
    assert_eq!(mode(&app, &other), AlphaMode::Mask(0.42));
    app.world_mut().entity_mut(camera).insert(Msaa::Off);
    app.update();
    assert_eq!(mode(&app, &leaf), AlphaMode::Mask(0.42));
    app.world_mut().entity_mut(camera).insert(Msaa::Sample4);
    app.update();
    assert_eq!(mode(&app, &leaf), AlphaMode::AlphaToCoverage);
}

#[test]
fn streamed_park_records_match_the_original_bytes() {
    let bytes = fs::read("data/park.bin").unwrap();
    let mut src = Reader(&bytes[4..]);
    let mut stream = ParkStream::new(
        std::io::BufReader::with_capacity(97, bytes.as_slice()),
        bytes.len() as u64,
    );
    let mut mapped = vec![false];
    loop {
        let tag = src.int();
        assert_eq!(stream.int(), tag);
        match tag {
            0 => break,
            1 => {
                let (record, normal) = src.material_record();
                assert!(stream.material_record() == (record, normal));
                mapped.push(normal);
            }
            2 => {
                assert_eq!(stream.int(), src.int());
                let id = src.int();
                assert_eq!(stream.int(), id);
                assert_eq!(stream.int(), src.int());
                let before = src.0;
                let normal = mapped[id as usize];
                src.mesh(normal);
                assert!(stream.mesh_record(normal) == &before[..before.len() - src.0.len()]);
            }
            _ => panic!("unexpected park tag"),
        }
    }
    assert!(src.0.is_empty());
    assert!(
        std::io::BufRead::fill_buf(&mut stream.input)
            .unwrap()
            .is_empty()
    );
    assert!(stream.buffer.len() < bytes.len() / 2);
}

#[test]
#[should_panic(expected = "truncated park record")]
fn reject_truncated_park_before_allocating_vertex_storage() {
    let bytes = b"CV03\xff\xff\xff\xff\0\0\0\0";
    ParkStream::new(bytes.as_slice(), bytes.len() as u64).mesh_record(true);
}

// Cup isolated foliage cards along their shared diagonal. Keep the
// perimeter fixed so twig attachments and silhouette edges stay put.
fn cup_canopy(raw: &mut RawMesh) {
    let mut uses = vec![0u8; raw.positions.len()];
    for &i in &raw.indices {
        uses[i as usize] = uses[i as usize].saturating_add(1);
    }
    let old = std::mem::take(&mut raw.indices);
    raw.indices.reserve(old.len());
    for pair in old.chunks(6) {
        let &[a, b, c, b2, d, c2] = pair else {
            raw.indices.extend_from_slice(pair);
            continue;
        };
        let corners = [a, b, d, c].map(|i| i as usize);
        if b != b2 || c != c2 || corners.map(|i| uses[i]) != [1, 2, 1, 2] {
            raw.indices.extend_from_slice(pair);
            continue;
        }
        let [p, q, r, s] = corners.map(|i| Vec3::from(raw.positions[i]));
        let span = p.distance(q).min(p.distance(s));
        let axis = (q - p).cross(s - p).normalize_or_zero();
        if span < 0.16 || axis.dot((r - q).cross(s - q)) <= 0. {
            raw.indices.extend_from_slice(pair);
            continue;
        }
        let mid = (q + s) * 0.5;
        let bend = span.min(1.6) * (0.09 + 0.033 * (mid.x * 2.1 + mid.z + mid.y).sin());
        let center = mid + axis * bend;
        let i = raw.positions.len() as u32;
        let [_, j, _, k] = corners;
        raw.positions.push(center.into());
        raw.lo = raw.lo.min(center);
        raw.hi = raw.hi.max(center);
        raw.uvs
            .push(Vec2::from(raw.uvs[j]).lerp(raw.uvs[k].into(), 0.5).into());
        raw.colors.push(
            Vec4::from(raw.colors[j])
                .lerp(raw.colors[k].into(), 0.5)
                .into(),
        );
        raw.normals.push(
            Vec3::from(raw.normals[j])
                .lerp(raw.normals[k].into(), 0.5)
                .normalize_or_zero()
                .into(),
        );
        if let Some(t) = &mut raw.tangents {
            t.push(t[j]);
        }
        for v in corners {
            let n = Vec3::from(raw.normals[v]);
            let radial = Vec3::from(raw.positions[v]) - mid;
            let curved = (n + radial.normalize_or_zero() * n.dot(axis) * 2. * bend / span)
                .normalize_or_zero();
            raw.normals[v] = curved.into();
            if let Some(t) = &mut raw.tangents {
                let tangent = Vec4::from(t[v]).truncate();
                t[v] = (tangent - curved * tangent.dot(curved))
                    .normalize_or_zero()
                    .extend(t[v][3])
                    .into();
            }
        }
        raw.indices.extend([a, b, i, b, d, i, d, c, i, c, a, i]);
    }
}

#[test]
fn isolated_card_keeps_boundary_and_shared_branches() {
    let mut card = RawMesh {
        positions: vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [1., 1., 0.]],
        uvs: vec![[0., 0.], [1., 0.], [0., 1.], [1., 1.]],
        colors: vec![[1.; 4]; 4],
        normals: vec![[0., 0., 1.]; 4],
        tangents: Some(vec![[1., 0., 0., -1.]; 4]),
        lo: Vec3::ZERO,
        hi: Vec3::new(1., 1., 0.),
        indices: vec![0, 1, 2, 1, 3, 2],
    };
    let edge = card.positions.clone();
    cup_canopy(&mut card);
    assert_eq!(&card.positions[..4], edge);
    assert_eq!(card.uvs[4], [0.5, 0.5]);
    assert!(card.hi.z > 0.);
    assert_eq!(card.indices.len(), 12);
    cup_canopy(&mut card);
    assert_eq!(card.positions.len(), 5);
    assert_eq!(card.tangents.unwrap().len(), 5);
}

// Timber rails are six separate UV islands. Project matching edge samples
// onto a rounded box so the bevels meet without welding across end grain.
fn round_rails(raw: &mut RawMesh) {
    if raw.positions.len() % 24 != 0 || raw.indices.len() != raw.positions.len() / 24 * 36 {
        return;
    }
    let old = std::mem::take(&mut raw.indices);
    for (block, tris) in old.chunks_exact(36).enumerate() {
        let start = block * 24;
        let points = &raw.positions[start..start + 24];
        let lo = points
            .iter()
            .map(|&p| Vec3::from(p))
            .fold(Vec3::MAX, Vec3::min);
        let hi = points
            .iter()
            .map(|&p| Vec3::from(p))
            .fold(Vec3::MIN, Vec3::max);
        let size = hi - lo;
        let axes = size
            .to_array()
            .into_iter()
            .filter(|&s| (0.035..=0.12).contains(&s))
            .count();
        let valid = axes == 2
            && size.max_element() > 0.25
            && tris.chunks_exact(6).enumerate().all(|(face, idx)| {
                let base = start + 4 * face;
                let [a, b, c, d] = std::array::from_fn(|j| Vec3::from(raw.positions[base + j]));
                let u = b - a;
                let v = c - a;
                let area = u.cross(v).length();
                let sides = size.to_array();
                let expected = sides.iter().product::<f32>() / size[face / 2];
                (area - expected).abs() < 0.00001
                    && (a + d - b - c).length() < 0.00005
                    && u[face / 2] == 0.
                    && v[face / 2] == 0.
                    && [a, b, c, d]
                        .iter()
                        .all(|p| (0..3).all(|k| p[k] == lo[k] || p[k] == hi[k]))
                    && (u.dot(v)).abs() < 1e-7
                    && idx
                        .iter()
                        .all(|&i| (base..base + 4).contains(&(i as usize)))
            });
        if !valid {
            raw.indices.extend_from_slice(tris);
            continue;
        }
        let radius = (size.min_element() * 0.14).min(0.009);
        for face in 0..6 {
            let base = start + face * 4;
            let offset = raw.positions.len() as u32;
            let [a, b, c] = std::array::from_fn(|j| Vec3::from(raw.positions[base + j]));
            let u = b - a;
            let v = c - a;
            let steps = |length: f32| {
                let t = radius / length;
                [0., t * 0.55, t, 1. - t, 1. - t * 0.55, 1.]
            };
            let [uv, bu, cv] = std::array::from_fn(|j| Vec2::from(raw.uvs[base + j]));
            for y in steps(v.length()) {
                for x in steps(u.length()) {
                    let p = a + x * u + y * v;
                    let core = p.clamp(lo + radius, hi - radius);
                    let normal = (p - core).normalize();
                    raw.positions.push((core + radius * normal).into());
                    raw.normals.push(normal.into());
                    raw.uvs.push((uv + x * (bu - uv) + y * (cv - uv)).into());
                    raw.colors.push(raw.colors[base]);
                    if let Some(ts) = &mut raw.tangents {
                        let dir = Vec4::from(ts[base]).truncate();
                        ts.push(
                            (dir - normal * dir.dot(normal))
                                .normalize_or_zero()
                                .extend(ts[base][3])
                                .into(),
                        );
                    }
                }
            }
            let reverse = u.cross(v).dot(Vec3::from(raw.normals[base])) < 0.;
            for y in 0..5 {
                for x in 0..5 {
                    let i = offset + y * 6 + x;
                    let mut cell = [i, i + 1, i + 7, i, i + 7, i + 6];
                    if reverse {
                        cell.reverse();
                    }
                    raw.indices.extend(cell);
                }
            }
        }
    }
}

#[test]
fn station_gate_bevels_preserve_bounds_and_winding() {
    let bytes = fs::read("data/park.bin").unwrap();
    let mut src = Reader(&bytes[4..]);
    let mut mapped = vec![false];
    loop {
        match src.int() {
            1 => mapped.push(src.material_record().1),
            2 => {
                let (part, id, surface) = (src.int(), src.int() as usize, src.int());
                let mut raw = src.mesh(mapped[id]);
                if part == 0 || surface != 42 || raw.positions.len() != 96 {
                    continue;
                }
                round_rails(&mut raw);
                assert_eq!(raw.indices.len(), 4 * 6 * 25 * 6);
                for tri in raw.indices.chunks_exact(3) {
                    let [a, b, c] =
                        std::array::from_fn(|j| Vec3::from(raw.positions[tri[j] as usize]));
                    assert!(a.cmpge(raw.lo - 1e-5).all() && a.cmple(raw.hi + 1e-5).all());
                    assert!(
                        (b - a)
                            .cross(c - a)
                            .dot(raw.normals[tri[0] as usize].into())
                            > 0.
                    );
                }
                break;
            }
            _ => panic!("missing timber gate"),
        }
    }
}

// Background buildings are rotated boxes. Keep the architectural details
// aligned with each block without depending on exported texture IDs.
fn skyline_finish(raw: &mut RawMesh) {
    let n = raw.positions.len();
    if !n.is_multiple_of(24) || raw.indices.len() != n / 24 * 36 {
        return;
    }
    for i in (0..n).step_by(24) {
        let pts = &raw.positions[i..i + 24];
        let lo = pts
            .iter()
            .map(|&p| Vec3::from(p))
            .fold(Vec3::MAX, Vec3::min);
        let hi = pts
            .iter()
            .map(|&p| Vec3::from(p))
            .fold(Vec3::MIN, Vec3::max);
        let size = hi - lo;
        let mid = (lo + hi) * 0.5;
        if size.x.min(size.z) < 6. || mid.xz().length() < 60. || hi.y < 7. {
            continue;
        }
        let seed = (mid.x * 31. + mid.z * 127.).round() as i32;
        let tint = [
            Vec3::new(0.98, 0.79, 0.62),
            Vec3::new(0.55, 0.69, 0.81),
            Vec3::new(0.72, 0.69, 0.57),
            Vec3::new(0.93, 0.95, 1.),
            Vec3::new(0.66, 0.53, 0.49),
        ][seed.rem_euclid(5) as usize];
        if size.y > 6. && lo.y.abs() < 0.2 {
            for j in i..i + 24 {
                let exposure = 0.58 + 0.42 * (raw.positions[j][1] - lo.y) / size.y;
                let c = Vec4::from(raw.colors[j]);
                raw.colors[j] = (c.truncate() * tint * exposure).extend(c.w).into();
            }
        } else if (0.49..0.56).contains(&size.y)
            && raw.colors[i].map(|v| (v * 255.).round() as u8) == [244, 227, 201, 255]
        {
            let indices = raw.indices[i / 24 * 36..i / 24 * 36 + 36].to_vec();
            if indices
                .iter()
                .any(|&k| !(i..i + 24).contains(&(k as usize)))
            {
                continue;
            }
            // Inset service room, dark ventilation band and projecting cap.
            // Uniform horizontal scaling keeps rotated roof edges parallel.
            let variant = seed.rem_euclid(4);
            if variant == 0 {
                continue;
            }
            let height = 1.45 + 0.58 * variant as f32;
            let offset = (Vec3::from(raw.positions[i]) - mid).xz() * 0.38;
            let center = Vec3::new(mid.x + offset.x, hi.y, mid.z + offset.y);
            for (bottom, h, scale, color) in [
                (0., height, 0.31, tint),
                (height - 0.53, 0.33, 0.316, Vec3::splat(0.2)),
                (height, 0.19, 0.35, Vec3::splat(0.84)),
            ] {
                let base = raw.positions.len() as u32;
                for j in i..i + 24 {
                    let delta = Vec3::from(raw.positions[j]) - mid;
                    let p = center
                        + Vec3::new(
                            delta.x * scale,
                            bottom + h * (0.5 + delta.y / size.y),
                            delta.z * scale,
                        );
                    raw.positions.push(p.into());
                    raw.normals.push(raw.normals[j]);
                    raw.uvs.push(raw.uvs[j]);
                    raw.colors.push(color.extend(1.).into());
                    if let Some(t) = &mut raw.tangents {
                        t.push(t[j]);
                    }
                    raw.hi = raw.hi.max(p);
                    raw.lo = raw.lo.min(p);
                }
                raw.indices
                    .extend(indices.iter().map(|&j| base + (j - i as u32)));
            }
        }
    }
}

#[test]
fn roof_additions_follow_the_original_batch() {
    let bytes = fs::read("data/park.bin").unwrap();
    let mut src = Reader(&bytes[4..]);
    let mut mapped = vec![false];
    let mut rooms = 0;
    loop {
        match src.int() {
            1 => mapped.push(src.material_record().1),
            2 => {
                let (part, id, flags) = (src.int(), src.int() as usize, src.int());
                let mut raw = src.mesh(mapped[id]);
                if part != 0 || id == 0 || flags != 44 {
                    continue;
                }
                let old = raw.positions.len();
                let bounds = (raw.lo, raw.hi);
                skyline_finish(&mut raw);
                let n = raw.positions.len();
                rooms += (n - old) / 72;
                assert_eq!(n, raw.uvs.len());
                assert_eq!(n, raw.colors.len());
                assert_eq!(n, raw.normals.len());
                if let Some(t) = raw.tangents {
                    assert_eq!(t.len(), n);
                }
                for &p in &raw.positions[old..] {
                    let v = Vec3::from(p);
                    assert!(v.xz().cmpge(bounds.0.xz()).all() && v.xz().cmple(bounds.1.xz()).all());
                    assert!(v.y <= raw.hi.y);
                }
            }
            0 => break,
            _ => unreachable!(),
        }
    }
    assert!(rooms > 10);
}

// Keep the walkable park, temple and paths level. Low mounds outside the
// park taper back down at the ground seam.
fn meadow_height(x: f32, z: f32) -> f32 {
    let smooth = |v: f32| {
        let t = v.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let outside = (x - 89.).max(-30. - x).max(z - 31.).max(-52. - z);
    let edge = (280. - x.abs()).min(240. - (z + 20.).abs());
    let envelope = smooth(outside / 12.) * smooth(edge / 26.);
    let rise = (0.14 * x + 0.55 * (z * 0.12).sin()).sin() * (0.19 * z - 0.04 * x).cos();
    let ridge = (0.29 * x + 0.32 * z).sin() * (0.18 * x - 0.37 * z).cos();
    envelope * (0.31 + 0.22 * rise + 0.08 * ridge)
}

#[test]
fn meadow_never_lifts_paths_or_exposes_the_ground_seam() {
    for x in -280..=280 {
        for z in (-260..=220).step_by(4) {
            let h = meadow_height(x as f32, z as f32);
            assert!((0.0..=0.62).contains(&h));
            if ((-30..=89).contains(&x) && (-52..=31).contains(&z))
                || x == -280
                || x == 280
                || z == -260
                || z == 220
            {
                assert_eq!(h, 0.);
            }
        }
    }
    assert!(meadow_height(10., -80.) > 0.);
}
// The baked first park shares its ruins across presets. Separate the drop
// arch from the neighbouring statue, keeping its stone, moss and inscription
// together. The plinths reach ground level at z=-16.5 and -21.5.
#[derive(Component)]
pub struct DropArch;

fn arch_point([x, y, z]: [f32; 3]) -> bool {
    (x - 9.).abs() < 1.1
        && if y > 8. {
            (z + 19.).abs() < 3.6
        } else {
            (x - 9.).abs() < 0.7 && ((z + 19.).abs() - 2.5).abs() < 0.7
        }
}

fn split_arch(raw: &mut RawMesh) -> Option<RawMesh> {
    let mut indices = Vec::new();
    let mut keep = Vec::new();
    for face in raw.indices.chunks_exact(3) {
        if face.iter().all(|&j| arch_point(raw.positions[j as usize])) {
            indices.extend_from_slice(face);
        } else {
            keep.extend_from_slice(face);
        }
    }
    if indices.is_empty() {
        return None;
    }
    raw.indices = keep;
    let mut arch = RawMesh {
        positions: raw.positions.clone(),
        normals: raw.normals.clone(),
        colors: raw.colors.clone(),
        uvs: raw.uvs.clone(),
        tangents: raw.tangents.clone(),
        indices,
        lo: Vec3::MAX,
        hi: Vec3::MIN,
    };
    arch.compact();
    for &p in &arch.positions {
        arch.lo = arch.lo.min(Vec3::from(p));
        arch.hi = arch.hi.max(Vec3::from(p));
    }
    Some(arch)
}

fn arch_transform(level: usize) -> Transform {
    match level {
        1 => Transform::from_scale(Vec3::new(1., 1.1, 1.)),
        2 => Transform::from_xyz(0., 0., -2.3),
        _ => Transform::IDENTITY,
    }
}

pub fn align_arch(
    track: Res<crate::ride::Track>,
    mut arches: Query<&mut Transform, With<DropArch>>,
) {
    let pose = arch_transform(track.level);
    for mut transform in &mut arches {
        if *transform != pose {
            *transform = pose;
        }
    }
}

#[test]
fn all_presets_clear_the_drop_arch() {
    for level in 1..=5 {
        let track = crate::ride::Track::load(level);
        let inverse = arch_transform(level).compute_affine().inverse();
        for i in 0..4096 {
            let pose = track.pose(track.length * i as f32 / 4096.);
            if (pose.translation.x - 9.).abs() > 4. {
                continue;
            }
            for x in [-0.95, 0., 0.95] {
                for y in [0., 0.55, 1.1, 1.65, 2.2] {
                    let point = inverse.transform_point3(pose.transform_point(Vec3::new(x, y, 0.)));
                    let offset = (point - Vec3::new(9., 0., -19.)).abs();
                    let pier = offset.x < 0.95 && (offset.z - 2.5).abs() < 0.95 && point.y < 8.7;
                    let beam = offset.x < 0.85 && offset.z < 3.4 && (point.y - 8.95).abs() < 0.65;
                    assert!(
                        !pier && !beam,
                        "preset {level}, sample {i}, local {point:?}"
                    );
                }
            }
        }
    }
}
