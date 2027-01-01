"""Batch rigid geometry by part and material. Build mip levels once, offline."""
from collections import defaultdict
from pathlib import Path
from struct import pack, unpack
from io import BytesIO
import sys
import numpy as np
from PIL import Image
from surfaces import surface_color, palm_frond, curve_normals, companions, detail, mip_chain, tangents


def city_glass(positions, colors):
    """Bake cooler exposed upper panes and darker street-level reflections."""
    # city.inc pane palette, in the exporter's linear RGBA8 encoding.
    palette = [(14,25,33), (9,16,24), (24,35,43), (38,47,49), (13,18,22)]
    panes = np.zeros(len(colors), dtype=bool)
    for tint in palette:
        panes |= (colors[:, :3] == tint).all(axis=1)
    result = colors.copy()
    h = np.clip((positions[panes, 1:2] - 1.) / 16., 0., 1.)
    exposure = h*h*(3.-2.*h)
    rgb = colors[panes, :3] * (.62 + .46*exposure) + exposure*[5., 13., 21.]
    result[panes, :3] = np.rint(rgb).astype('u1')
    return result


def indexed_faces(meshes, remap):
    """Only collapse repeated index triples, never coincident UV islands."""
    base = 0
    faces = []
    for mesh in meshes:
        faces.append(remap[mesh[4]+np.uint32(base)])
        base += len(mesh[0])//12
    ids = np.concatenate(faces)
    a, b, c = ids.T
    ids = ids[(a != b) & (b != c) & (c != a)]
    if not len(ids):
        return ids
    # Rotate to the smallest corner without reversing winding. Preserve
    # the original draw order and provoking vertex for surviving faces.
    columns = (ids.argmin(axis=1)[:, None] + np.arange(3)) % 3
    key = np.ascontiguousarray(np.take_along_axis(ids, columns, axis=1))
    _, first = np.unique(key.view('V12'), return_index=True)
    return ids[np.sort(first)]


def material(dest, image, card, normal, orm, catalog=None, owner=False, *, albedo=False):
    # The index counts records, including duplicate entries in course 1.
    # Compare the entire encoded payload, including detail maps and mips.
    out = BytesIO() if catalog is not None else dest
    out.write(pack('<I', 1))
    mip_chain(out, image, card, albedo=albedo)
    detail(out, normal, orm)
    if catalog is not None:
        record = out.getvalue()
        if owner:
            catalog.append(record)
        elif record in catalog:
            dest.write(pack('<II', 3, catalog.index(record)))
            return
        dest.write(record)


def bake(folder, suffix, catalog=None):
    groups = defaultdict(list)
    with (folder/f'scene{suffix}.raw').open('rb') as src, (folder/f'park{suffix}.bin').open('wb') as dest:
        dest.write(b'CV04' if catalog is not None and suffix != 1 else b'CV03')
        mapped = [False]
        cards = set()
        hedge = {}
        softened = 0
        while True:
            tag, = unpack('<I', src.read(4))
            if tag == 0:
                break
            if tag == 1:
                length, = unpack('<I',src.read(4))
                path = src.read(length).decode()
                w,h = unpack('<II',src.read(8))
                img = Image.frombytes('RGBA',(w,h),src.read(w*h*4))
                img = surface_color(folder, path, img)
                card = path.startswith('res://assets/foliage/') and 'card_paint' in path
                if path.startswith('res://assets/foliage/hedge_paint'):
                    hedge[len(mapped)] = img
                if card:
                    cards.add(len(mapped))
                normal, orm = companions(folder,path)
                mapped.append(normal is not None)
                scan = path.startswith(('res://assets/wood/', 'res://assets/ground/cobble_'))
                material(dest, img, card, normal, orm, catalog, suffix == 1,
                         albedo=scan and img.getchannel('A').getextrema() == (255,255))
                continue
            assert tag == 2
            part,tex,surface,n,k = unpack('<5I',src.read(20))
            if tex in cards:
                surface |= (1<<11) | 1
            pos = np.frombuffer(src.read(n*12),'<f4').reshape(-1,3)
            norm = np.frombuffer(src.read(n*12),'<f4').reshape(-1,3)
            uv = src.read(n*8)
            color = np.frombuffer(src.read(n*16),'<f4').reshape(-1,4)
            idx = np.frombuffer(src.read(k*4),'<u4').reshape(-1,3)
            # Godot and Bevy use opposite front-face winding.
            tile = (0,0) if part else tuple(np.floor(pos.mean(0)[[0,2]]/16))
            groups[part,tex,surface,tile].append((pos.tobytes(),(norm*127).round().astype('i1').tobytes(),
                uv, (color.clip(0,1)*255).round().astype('u1').tobytes(),idx[:,::-1]))
        # Append generated atlases after the source textures to retain IDs.
        palms = {}
        for _,tex,surface,_ in groups:
            if surface & 4096 and tex not in palms:
                palms[tex] = len(mapped)
                cards.add(len(mapped))
                mapped.append(False)
                material(dest, palm_frond(hedge[tex]), True, None, None, catalog, suffix == 1)
        for (part,tex,surface,_),meshes in groups.items():
            if surface & 4096:
                tex = palms[tex]
                surface = (surface & ~4096) | 2049
            n = sum(len(m[0])//12 for m in meshes)
            # Weld only byte-identical vertices, preserving UV seams, hard edges
            # and triangle order. Retain first-use order for vertex fetch locality.
            streams = [np.frombuffer(b''.join(m[i] for m in meshes), 'u1').reshape(n, size)
                       for i, size in enumerate((12, 3, 8, 4))]
            if tex not in cards and not surface & 1:
                smooth = curve_normals(streams[0].view('<f4'), streams[1].view('i1'))
                softened += np.count_nonzero(np.any(smooth != streams[1].view('i1'),axis=1))
                streams[1] = smooth.view('u1')
            vertices = np.concatenate(streams, axis=1).view('V27').ravel()
            _, first, inverse = np.unique(vertices, return_index=True, return_inverse=True)
            order = first.argsort()
            keep = first[order]
            remap = order.argsort()[inverse.ravel()].astype('<u4')
            assert np.array_equal(vertices[keep][remap], vertices)
            triangles = indexed_faces(meshes, remap)
            if not triangles.size:
                continue
            dest.write(pack('<6I',2,part,tex,surface,len(keep),triangles.size))
            # Untextured facade glass: roughness 7/31 and metallic 9/31.
            if part == 0 and tex == 0 and surface == (7 << 1 | 9 << 6):
                streams[3] = city_glass(streams[0].view('<f4'), streams[3])
            for stream in streams:
                dest.write(stream[keep].tobytes())
            if mapped[tex]:
                positions = streams[0][keep].view('<f4')
                normals = streams[1][keep].view('i1').astype('f4')
                uv = streams[2][keep].view('<f4')
                dest.write(tangents(positions,uv,normals,triangles))
            dest.write(triangles.tobytes())
        dest.write(bytes(4))
    print(len(groups), 'mesh batches,',sum(mapped),'normal maps,',softened,'smoothed vertices,',len(cards),'leaf atlases')


if __name__ == '__main__':
    catalog = []
    for suffix in ['', 1, 2, 3, 4, 5, 6, 7]:
        bake(Path(sys.argv[1]), suffix, catalog if suffix in range(1, 6) else None)
