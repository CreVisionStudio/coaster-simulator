use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::Indices,
    prelude::*,
    render::render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
};
use std::{
    collections::{HashMap, HashSet},
    fs,
};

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
    fn texture_data(&mut self) -> (u32, u32, u32, &'a [u8]) {
        let width = self.int();
        let height = self.int();
        let levels = self.int();
        let size = (0..levels)
            .map(|i| (width >> i).max(1) * (height >> i).max(1) * 4)
            .sum::<u32>();
        (width, height, levels, self.bytes(size as usize))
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
    fn mesh(&mut self, mapped: bool, cell: f32) -> RawMesh {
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
        let tangents = mapped.then(|| self.tangents(n));
        let indices: Vec<u32> = (0..k).map(|_| self.int()).collect();
        assert!(k.is_multiple_of(3) && indices.iter().all(|&i| (i as usize) < n));
        RawMesh::new(
            &positions,
            &normals,
            &uvs,
            &colors,
            tangents.as_deref(),
            &indices,
            cell,
        )
    }
}

/// CPU-side mesh so static park geometry can be decimated and merged
/// before upload. The baked park is ~4.2M triangles in ~1650 meshes;
/// vertex clustering plus duplicate-triangle removal cuts that to
/// roughly a third, and merging by material+spatial chunk cuts draw
/// calls by an order of magnitude. Both matter far more on weak GPUs
/// (and software rendering) than the small geometric error costs.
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
// These keys come from our own baked geometry.
type FastMap<K, V> = HashMap<K, V, bevy::platform::hash::FixedHasher>;
type FastSet<K> = HashSet<K, bevy::platform::hash::FixedHasher>;

impl RawMesh {
    fn new(
        positions: &[[f32; 3]],
        normals: &[[f32; 3]],
        uvs: &[[f32; 2]],
        colors: &[[f32; 4]],
        tangents: Option<&[[f32; 4]]>,
        indices: &[u32],
        cell: f32,
    ) -> Self {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in positions {
            lo = lo.min(Vec3::from(*p));
            hi = hi.max(Vec3::from(*p));
        }
        if positions.is_empty() {
            lo = Vec3::ZERO;
            hi = Vec3::ZERO;
        }
        // Vertex clustering: vertices landing in the same grid cell
        // collapse to the first one. Cell size is chosen by mesh size
        // at the call site so near/small props keep their shape.
        let mut map: FastMap<(i32, i32, i32), u32> =
            FastMap::with_capacity_and_hasher(positions.len(), default());
        let mut remap = vec![0u32; positions.len()];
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
        let positions: Vec<_> = keep.iter().map(|&i| positions[i]).collect();
        let normals: Vec<_> = keep.iter().map(|&i| normals[i]).collect();
        let uvs: Vec<_> = keep.iter().map(|&i| uvs[i]).collect();
        let colors: Vec<_> = keep.iter().map(|&i| colors[i]).collect();
        let tangents = tangents.map(|t| keep.iter().map(|&i| t[i]).collect());
        // Drop degenerate and duplicate triangles (the bake contains
        // many exact duplicates, e.g. repeated grass blades).
        let mut seen: FastSet<(u32, u32, u32)> =
            FastSet::with_capacity_and_hasher(indices.len() / 3, default());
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
        Self {
            positions,
            normals,
            uvs,
            colors,
            tangents,
            indices: out,
            lo,
            hi,
        }
    }
    fn clustered(&self, cell: f32) -> RawMesh {
        RawMesh::new(
            &self.positions,
            &self.normals,
            &self.uvs,
            &self.colors,
            self.tangents.as_deref(),
            &self.indices,
            cell,
        )
    }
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
    // Greedy merging and degenerate removal leave unreferenced vertices.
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
        self.indices = greedy_planar(
            &self.positions,
            &self.normals,
            &self.uvs,
            &self.colors,
            std::mem::take(&mut self.indices),
        );
        let before = self.positions.len();
        self.compact();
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
    fn diag(&self) -> f32 {
        (self.hi - self.lo).length()
    }
    fn center(&self) -> Vec3 {
        (self.lo + self.hi) * 0.5
    }
}

/// Greedy meshing for planar regions (Minecraft-style): triangles that
/// share a plane and have affine UV/color over that plane are replaced
/// by a triangulation of their boundary loop, deleting every interior
/// vertex. Ground, walls, roofs and platforms in the bake are dense
/// grids of coplanar triangles, so this is where most triangles hide.
/// Groups whose UV/color are not affine (texture seams, gradients) or
/// whose boundary is not a single loop are left untouched.
fn greedy_planar(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    colors: &[[f32; 4]],
    indices: Vec<u32>,
) -> Vec<u32> {
    let tris: Vec<[u32; 3]> = indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]])
        .collect();
    let mut groups: FastMap<(i32, i32, i32, i32), Vec<usize>> = default();
    for (i, t) in tris.iter().enumerate() {
        let n = Vec3::from(normals[t[0] as usize]);
        if n.length_squared() < 0.5 {
            continue;
        }
        let offset = n.dot(Vec3::from(positions[t[0] as usize]));
        let key = (
            (n.x * 10.).round() as i32,
            (n.y * 10.).round() as i32,
            (n.z * 10.).round() as i32,
            (offset * 10.).round() as i32,
        );
        groups.entry(key).or_default().push(i);
    }
    let mut replaced = vec![false; tris.len()];
    let mut out: Vec<u32> = Vec::with_capacity(indices.len());
    for (_, group) in groups {
        if group.len() < 12 {
            continue;
        }
        // Split into edge-connected components: a merged chunk holds
        // many separate objects that happen to share a plane.
        let mut edge_tris: FastMap<(u32, u32), Vec<usize>> = default();
        for &i in &group {
            let t = tris[i];
            for e in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let key = if e.0 < e.1 { e } else { (e.1, e.0) };
                edge_tris.entry(key).or_default().push(i);
            }
        }
        let mut seen: FastSet<usize> = default();
        for &seed in &group {
            if !seen.insert(seed) {
                continue;
            }
            let mut component = vec![seed];
            let mut stack = vec![seed];
            while let Some(i) = stack.pop() {
                let t = tris[i];
                for e in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    let key = if e.0 < e.1 { e } else { (e.1, e.0) };
                    if let Some(neighbors) = edge_tris.get(&key) {
                        for &j in neighbors {
                            if seen.insert(j) {
                                component.push(j);
                                stack.push(j);
                            }
                        }
                    }
                }
            }
            if component.len() < 12 {
                continue;
            }
            if let Some(loop_tris) =
                greedy_group(positions, normals, uvs, colors, &tris, &component)
                && loop_tris.len() < component.len()
            {
                for &i in &component {
                    replaced[i] = true;
                }
                for t in loop_tris {
                    out.extend_from_slice(&t);
                }
            }
        }
    }
    for (i, t) in tris.iter().enumerate() {
        if !replaced[i] {
            out.extend_from_slice(t);
        }
    }
    out
}

fn greedy_group(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    colors: &[[f32; 4]],
    tris: &[[u32; 3]],
    group: &[usize],
) -> Option<Vec<[u32; 3]>> {
    let n = Vec3::from(normals[tris[group[0]][0] as usize]).normalize();
    let helper = if n.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    let u = n.cross(helper).normalize();
    let v = n.cross(u);
    let proj = |i: u32| {
        let p = Vec3::from(positions[i as usize]);
        Vec2::new(p.dot(u), p.dot(v))
    };
    // UV and color must be affine over the plane, otherwise deleting
    // interior vertices would change interpolation.
    let verts: HashSet<u32> = group.iter().flat_map(|&i| tris[i]).collect();
    let seed: Vec<u32> = tris[group[0]].to_vec();
    let (a, b, c) = (proj(seed[0]), proj(seed[1]), proj(seed[2]));
    let det = (b - a).perp_dot(c - a);
    if det.abs() < 1e-9 {
        return None;
    }
    let bary = |p: Vec2| {
        let w1 = (p - a).perp_dot(c - a) / det;
        let w2 = (b - a).perp_dot(p - a) / det;
        (1. - w1 - w2, w1, w2)
    };
    for &i in &verts {
        let (w0, w1, w2) = bary(proj(i));
        let uv = Vec2::from(uvs[seed[0] as usize]) * w0
            + Vec2::from(uvs[seed[1] as usize]) * w1
            + Vec2::from(uvs[seed[2] as usize]) * w2;
        if uv.distance(Vec2::from(uvs[i as usize])) > 0.01 {
            return None;
        }
        for ch in 0..4 {
            let col = colors[seed[0] as usize][ch] * w0
                + colors[seed[1] as usize][ch] * w1
                + colors[seed[2] as usize][ch] * w2;
            if (col - colors[i as usize][ch]).abs() > 0.05 {
                return None;
            }
        }
        // Normal must stay constant across the group.
        if Vec3::from(normals[i as usize]).dot(n) < 0.99 {
            return None;
        }
    }
    // Boundary edges are directed edges with no reverse counterpart.
    let mut edges: HashSet<(u32, u32)> = HashSet::new();
    for &i in group {
        let t = tris[i];
        for e in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            edges.insert(e);
        }
    }
    let mut next: HashMap<u32, u32> = HashMap::new();
    for &(a, b) in &edges {
        if !edges.contains(&(b, a)) && next.insert(a, b).is_some() {
            return None; // branching boundary: not a simple loop
        }
    }
    if next.len() < 3 {
        return None;
    }
    let start = *next.keys().next().unwrap();
    let mut loop_verts = vec![start];
    let mut cur = start;
    loop {
        cur = *next.get(&cur)?;
        if cur == start {
            break;
        }
        loop_verts.push(cur);
        if loop_verts.len() > next.len() {
            return None;
        }
    }
    if loop_verts.len() != next.len() {
        return None; // multiple loops / holes: keep original
    }
    // Ear clipping in plane coordinates.
    let pts: Vec<Vec2> = loop_verts.iter().map(|&i| proj(i)).collect();
    let area: f32 = pts
        .iter()
        .zip(pts.iter().cycle().skip(1))
        .map(|(a, b)| a.perp_dot(*b))
        .sum();
    let sign = area.signum();
    if sign == 0. {
        return None;
    }
    let mut idx: Vec<usize> = (0..loop_verts.len()).collect();
    let mut result = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 {
        guard += 1;
        if guard > loop_verts.len() * loop_verts.len() {
            return None;
        }
        let mut clipped = false;
        for w in 0..idx.len() {
            let (ia, ib, ic) = (
                idx[(w + idx.len() - 1) % idx.len()],
                idx[w],
                idx[(w + 1) % idx.len()],
            );
            let (pa, pb, pc) = (pts[ia], pts[ib], pts[ic]);
            if (pb - pa).perp_dot(pc - pb) * sign <= 0. {
                continue; // reflex
            }
            let inside = idx.iter().any(|&j| {
                if j == ia || j == ib || j == ic {
                    return false;
                }
                let p = pts[j];
                (pb - pa).perp_dot(p - pa) * sign > 0.
                    && (pc - pb).perp_dot(p - pb) * sign > 0.
                    && (pa - pc).perp_dot(p - pc) * sign > 0.
            });
            if inside {
                continue;
            }
            result.push([loop_verts[ia], loop_verts[ib], loop_verts[ic]]);
            idx.remove(w);
            clipped = true;
            break;
        }
        if !clipped {
            return None;
        }
    }
    result.push([loop_verts[idx[0]], loop_verts[idx[1]], loop_verts[idx[2]]]);
    Some(result)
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
    let mut shared = Vec::new();
    if day.office.custom.is_none() {
        let level = day.office.prefab;
        let ready = courses.take(level, &mut images, &mut shared);
        courses.first = Some((level, ready));
    }
    commands.insert_resource(courses);
    let start = std::time::Instant::now();
    let data = fs::read("data/park.bin").expect("Run ./prepare.sh");
    let mut src = Reader(&data);
    assert_eq!(src.bytes(4), b"CV03");
    load_geometry(
        start,
        "data/park.bin",
        Geometry::Baked(src, &shared),
        vec![StandardMaterial::default()],
        Layer::Park,
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
    );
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

type Shared = (std::sync::Arc<[u8]>, StandardMaterial);
type ReadyCourse = (Vec<StandardMaterial>, Vec<Surface>);

struct Surface {
    part: usize,
    id: usize,
    flags: u32,
    mesh: RawMesh,
}

enum Geometry<'a> {
    Baked(Reader<'a>, &'a [Shared]),
    Course(std::vec::IntoIter<Surface>),
}

fn cell_size(part: usize, decor: bool) -> f32 {
    if part != 0 || decor {
        0.02
    } else {
        std::env::var("COASTER_CELL")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.30)
    }
}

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

fn matching(shared: &[Shared], record: &[u8]) -> Option<StandardMaterial> {
    shared
        .iter()
        .find(|(bytes, _)| bytes.as_ref() == record)
        .map(|(_, mat)| mat.clone())
}

struct CourseFile {
    table: Vec<CourseMaterial>,
    geometry: Vec<Surface>,
}

impl CourseFile {
    fn read(level: usize, shared: &[Shared]) -> std::io::Result<Self> {
        let bytes = fs::read(format!("data/park{level}.bin"))?;
        let mut src = Reader(&bytes);
        assert_eq!(src.bytes(4), b"CV03", "Run ./prepare.sh");
        let mut table = Vec::new();
        let mut mapped = vec![false];
        while src.0.starts_with(&1u32.to_le_bytes()) {
            src.int();
            let (record, normal) = src.material_record();
            mapped.push(normal);
            table.push(match matching(shared, record) {
                Some(mat) => CourseMaterial::Shared(mat),
                None => CourseMaterial::Packed(record.into()),
            });
        }
        // Decode and cluster while the current course is still in use.
        // Only the main thread creates Bevy assets and entities.
        let mut geometry = Vec::new();
        loop {
            match src.int() {
                0 => break,
                2 => {
                    let part = src.int() as usize;
                    let id = src.int() as usize;
                    let flags = src.int();
                    let mesh = src.mesh(mapped[id], cell_size(part, false));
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
        assert!(src.0.is_empty());
        Ok(Self { table, geometry })
    }
}

#[derive(Default, Resource)]
pub struct CourseCache {
    first: Option<(usize, ReadyCourse)>,
    // Keep one paint scheme per preset. Never reuse an edited rail.
    rails: HashMap<usize, (usize, Mesh3d, MeshMaterial3d<StandardMaterial>)>,
    pending: HashMap<usize, bevy::tasks::Task<std::io::Result<CourseFile>>>,
}

impl CourseCache {
    // Called only on the first visit to each preset. Background jobs never
    // touch the asset stores. The matching bytes are freed after the last job.
    fn take(
        &mut self,
        level: usize,
        images: &mut Assets<Image>,
        shared: &mut Vec<Shared>,
    ) -> ReadyCourse {
        if self.first.as_ref().is_some_and(|(l, _)| *l == level) {
            return self.first.take().unwrap().1;
        }
        let job = self.pending.remove(&level);
        let first = job.is_none();
        let file = match job {
            Some(task) => bevy::tasks::block_on(task),
            None => CourseFile::read(level, &[]),
        }
        .expect("Run ./prepare.sh");
        let mut textures = vec![StandardMaterial::default()];
        for entry in file.table {
            textures.push(match entry {
                CourseMaterial::Shared(mat) => mat,
                CourseMaterial::Packed(bytes) => {
                    let mat = Reader(&bytes).material(images);
                    if first {
                        shared.push((bytes, mat.clone()));
                    }
                    mat
                }
            });
        }
        if first {
            let shared = std::sync::Arc::new(shared.clone());
            for other in 1..=5 {
                if other != level {
                    let shared = shared.clone();
                    let job = bevy::tasks::AsyncComputeTaskPool::get()
                        .spawn(async move { CourseFile::read(other, &shared) });
                    self.pending.insert(other, job);
                }
            }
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
    // Only immutable baked chunks are retained. The editable course and
    // painted running rails are rebuilt from the current design and theme.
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
        if current.as_ref().is_some_and(|(_, _, plan)| plan.is_some()) || track.level != level {
            *track = crate::ride::Track::load(level);
        }
        if !cached {
            let start = std::time::Instant::now();
            let (textures, geometry) = courses.take(level, &mut images, &mut Vec::new());
            load_geometry(
                start,
                &format!("data/park{level}.bin"),
                Geometry::Course(geometry.into_iter()),
                textures,
                Layer::Primary(level),
                &mut commands,
                &mut meshes,
                &mut materials,
                &mut images,
            );
        }
    }
    let pair = if design.is_some() {
        crate::rails::pair(&track, theme, &mut meshes, &mut materials)
    } else if let Some((paint, mesh, material)) = courses.rails.get(&level)
        && *paint == theme
    {
        (mesh.clone(), material.clone())
    } else {
        let pair = crate::rails::pair(&track, theme, &mut meshes, &mut materials);
        courses
            .rails
            .insert(level, (theme, pair.0.clone(), pair.1.clone()));
        pair
    };
    commands.spawn((Rails, pair));
    for e in &rails {
        commands.entity(e).despawn();
    }
    *current = Some((level, theme, design.cloned()));
}
fn chunk_m() -> f32 {
    std::env::var("COASTER_CHUNK")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(48.)
}
pub enum Layer {
    Decor,
    Park,
    Primary(usize),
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
    let start = std::time::Instant::now();
    let data = fs::read(path).expect("Run ./prepare.sh from bevy first");
    let mut src = Reader(&data);
    assert_eq!(
        src.bytes(4),
        b"CV03",
        "Run ./prepare.sh to update park materials"
    );
    load_geometry(
        start,
        path,
        Geometry::Baked(src, &[]),
        vec![StandardMaterial::default()],
        layer,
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
    // Static geometry merged by material + 24m spatial chunk.
    let mut merged: HashMap<
        (usize, u32, i32, i32),
        (
            Handle<StandardMaterial>,
            Handle<StandardMaterial>,
            RawMesh,
            RawMesh,
        ),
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
            Geometry::Baked(src, shared) => match src.int() {
                0 => {
                    assert!(src.0.is_empty());
                    break;
                }
                1 => {
                    let (record, _) = src.material_record();
                    textures.push(
                        matching(shared, record).unwrap_or_else(|| Reader(record).material(images)),
                    );
                    continue;
                }
                2 => {
                    let part = src.int() as usize;
                    let id = src.int() as usize;
                    let flags = src.int();
                    let mapped = textures[id].normal_map_texture.is_some();
                    let mesh = src.mesh(mapped, cell_size(part, matches!(layer, Layer::Decor)));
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
            shade_canopy(&mut raw);
        }
        triangles += raw.indices.len() / 3;
        if part == 0 && matches!(layer, Layer::Park | Layer::Primary(_)) {
            let c = raw.center();
            let key = (
                id,
                surface,
                (c.x / chunk_m()).floor() as i32,
                (c.z / chunk_m()).floor() as i32,
            );
            // Far LOD: same chunk clustered at 35cm cells,
            // swapped in beyond 40m by VisibilityRange.
            let far = raw.clustered(
                std::env::var("COASTER_FAR_CELL")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(1.6),
            );
            match merged.entry(key) {
                std::collections::hash_map::Entry::Occupied(mut e) => {
                    e.get_mut().2.append(raw);
                    e.get_mut().3.append(far);
                }
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert((mat.clone(), flat.clone(), raw, far));
                }
            }
            count += 1;
            continue;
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
        if let Layer::Primary(level) = layer {
            entity.insert((PrefabChunk(level), Visibility::Inherited));
        }
        count += 1;
    }
    assert!(count > 0);
    let decoded = start.elapsed();
    let chunks = merged.len();
    // Process independent near/far pairs on Bevy workers. Asset stores
    // and Commands remain on this system's thread.
    let ready = bevy::tasks::ComputeTaskPool::get().scope(|scope| {
        for (mat, flat, near, far) in merged.into_values() {
            scope.spawn(async move {
                let pair = [near, far].map(|raw| (raw.lo, raw.hi, raw.into_mesh()));
                (mat, flat, pair)
            });
        }
    });
    for (mat, flat, pair) in ready {
        for ((lo, hi, mesh), (range, shadow)) in pair
            .into_iter()
            .zip([(0. ..14., true), (14. ..150., false)])
        {
            let mut entity = commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(mat.clone()),
                FlatMaterial(mat.clone(), flat.clone()),
                bevy::camera::primitives::Aabb::from_min_max(lo, hi),
                bevy::camera::visibility::VisibilityRange {
                    start_margin: range.start..range.start,
                    end_margin: range.end..range.end,
                    use_aabb: true,
                },
            ));
            if !shadow {
                entity.insert(bevy::light::NotShadowCaster);
            }
            if let Layer::Primary(level) = layer {
                entity.insert((PrefabChunk(level), Visibility::Inherited));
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
    for level in [1, 2, 3, 4, 5, 1, 0, 1] {
        {
            let mut day = app.world_mut().resource_mut::<Day>();
            day.office.prefab = level.max(1);
            day.office.custom = (level == 0).then(|| Plan::preset(3));
        }
        app.update();
        let world = app.world_mut();
        // The first two baked courses use the same texture records.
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
            let rail = world
                .query_filtered::<&Mesh3d, With<Rails>>()
                .single(world)
                .unwrap();
            active.push(rail.0.id());
            active.sort_unstable();
            if let Some(previous) = seen.insert(level, active.clone()) {
                assert_eq!(active, previous);
            }
            assert_eq!(world.resource::<Track>().length, Track::load(level).length);
        }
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
    let shared = vec![(bytes.clone().into(), StandardMaterial::default())];
    let mut src = Reader(&bytes);
    let (record, mapped) = src.material_record();
    assert!(mapped && src.0.is_empty());
    assert!(matching(&shared, record).is_some());
    *bytes.last_mut().unwrap() ^= 1;
    assert!(matching(&shared, &bytes).is_none());
}
