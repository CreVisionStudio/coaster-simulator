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
        RawMesh::new(positions, normals, uvs, colors, tangents, indices, cell)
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
impl RawMesh {
    fn new(
        positions: Vec<[f32; 3]>,
        normals: Vec<[f32; 3]>,
        uvs: Vec<[f32; 2]>,
        colors: Vec<[f32; 4]>,
        tangents: Option<Vec<[f32; 4]>>,
        indices: Vec<u32>,
        cell: f32,
    ) -> Self {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in &positions {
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
        let mut map: HashMap<(i32, i32, i32), u32> = HashMap::new();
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
        let pick = |i: &usize| *i;
        let positions: Vec<_> = keep.iter().map(|&i| positions[pick(&i)]).collect();
        let normals: Vec<_> = keep.iter().map(|&i| normals[i]).collect();
        let uvs: Vec<_> = keep.iter().map(|&i| uvs[i]).collect();
        let colors: Vec<_> = keep.iter().map(|&i| colors[i]).collect();
        let tangents = tangents.map(|t| keep.iter().map(|&i| t[i]).collect());
        // Drop degenerate and duplicate triangles (the bake contains
        // many exact duplicates, e.g. repeated grass blades).
        let mut seen: HashSet<(u32, u32, u32)> = HashSet::new();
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
            self.positions.clone(),
            self.normals.clone(),
            self.uvs.clone(),
            self.colors.clone(),
            self.tangents.clone(),
            self.indices.clone(),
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
        self.indices
            .extend(other.indices.iter().map(|i| i + base));
        self.lo = self.lo.min(other.lo);
        self.hi = self.hi.max(other.hi);
    }
    pub(crate) fn into_mesh(mut self) -> Mesh {
        self.indices = greedy_planar(
            &self.positions,
            &self.normals,
            &self.uvs,
            &self.colors,
            std::mem::take(&mut self.indices),
        );
        if std::env::var_os("COASTER_TRI_LOG").is_some() {
            println!("MESH triangles={}", self.indices.len() / 3);
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices));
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
    let mut groups: HashMap<(i32, i32, i32, i32), Vec<usize>> = HashMap::new();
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
        let mut edge_tris: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        for &i in &group {
            let t = tris[i];
            for e in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let key = if e.0 < e.1 { e } else { (e.1, e.0) };
                edge_tris.entry(key).or_default().push(i);
            }
        }
        let mut seen: HashSet<usize> = HashSet::new();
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
pub struct FlatMaterial(
    pub Handle<StandardMaterial>,
    pub Handle<StandardMaterial>,
);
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
                let flat = flat_cache.entry((id, surface)).or_insert_with(|| {
                    let mut m = materials.get(&mat.clone()).unwrap().clone();
                    m.normal_map_texture = None;
                    m.occlusion_texture = None;
                    m.metallic_roughness_texture = None;
                    // Unlit: baked vertex colors already carry most shading,
                    // and skipping PBR lighting is the single biggest
                    // fragment saving at Eco/Low.
                    m.unlit = true;
                    materials.add(m)
                }).clone();
                // Moving parts and decor keep fine detail; static park
                // geometry clusters harder (see RawMesh).
                let cell = if part != 0 || matches!(layer, Layer::Decor) {
                    0.02
                } else {
                    std::env::var("COASTER_CELL")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0.15)
                };
                if matches!(layer, Layer::Decor) {
                    let raw = src.mesh(mapped, cell);
                    triangles += raw.indices.len() / 3;
                    library.0[part].push((meshes.add(raw.into_mesh()), mat.clone()));
                    count += 1;
                    continue;
                }
                if part >= 100 {
                    let _ = src.mesh(mapped, cell);
                    continue;
                }
                let raw = src.mesh(mapped, cell);
                triangles += raw.indices.len() / 3;
                if part == 0 && matches!(layer, Layer::Park | Layer::Primary) {
                    let c = raw.center();
                    let key = (
                        id,
                        surface,
                        (c.x / 32.).floor() as i32,
                        (c.z / 32.).floor() as i32,
                    );
                    // Far LOD: same chunk clustered at 35cm cells,
                    // swapped in beyond 40m by VisibilityRange.
                    let far = raw.clustered(
                        std::env::var("COASTER_FAR_CELL")
                            .ok()
                            .and_then(|v| v.parse().ok())
                            .unwrap_or(0.8),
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
                    45.
                } else if diag < 6. {
                    80.
                } else if diag < 16. {
                    130.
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
                if matches!(layer, Layer::Primary) {
                    entity.insert(Rails);
                }
                count += 1;
            }
            tag => panic!("unknown record {tag}"),
        }
    }
    assert!(count > 0 && src.0.is_empty());
    let chunks = merged.len();
    for (_, (mat, flat, near, far)) in merged {
        for (raw, range, shadow) in [
            (near, 0. ..20., true),
            (far, 20. ..190., false),
        ] {
            let (lo, hi) = (raw.lo, raw.hi);
            let mut entity = commands.spawn((
                Mesh3d(meshes.add(raw.into_mesh())),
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
            if matches!(layer, Layer::Primary) {
                entity.insert(Rails);
            }
        }
    }
    if matches!(layer, Layer::Decor) {
        commands.insert_resource(library);
    }
    println!("SURFACES {count} chunks={chunks} triangles={triangles}");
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
