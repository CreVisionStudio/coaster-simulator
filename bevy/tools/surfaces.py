"""Pack small linear PBR textures and tangent frames at export time."""
from pathlib import Path
from struct import pack
import numpy as np
from PIL import Image


def mip_chain(out, image):
    out.write(pack('<3I', *image.size, max(image.size).bit_length()))
    while True:
        out.write(image.tobytes())
        if image.size == (1, 1):
            break
        image = image.resize(tuple(max(1, n//2) for n in image.size), Image.Resampling.LANCZOS)


def companions(folder, name):
    # Limit lookups to the source material's sibling files in the export.
    if not name.startswith('res://assets/') or not ("_color" in name or "_paint" in name):
        return None, None
    path = (folder / name[6:]).resolve()
    if not path.is_relative_to((folder/'assets').resolve()):
        return None, None

    def sibling(kind):
        file = path.with_name(path.name.replace("_color" if "_color" in path.name else "_paint", '_'+kind))
        if not file.is_file():
            return None
        with Image.open(file) as src:
            src.thumbnail((512, 512))
            return src.convert('RGBA')

    normal = sibling('normal')
    rough = sibling('rough')
    ao = sibling('ao')
    if rough is None and ao is None:
        return normal, None
    size = (rough or ao).size
    white = Image.new('L', size, 255)
    occlusion = ao.convert('L').resize(size) if ao else white
    # Preserve the scalar finish and attenuate only local highlights.
    gloss = rough.convert('L').point(lambda v: 155+v*.39) if rough else white
    return normal, Image.merge('RGBA', (occlusion, gloss, white, white))


def detail(out, normal, orm):
    out.write(pack('<I', int(normal is not None) | (int(orm is not None)<<1)))
    for image in (normal, orm):
        if image is not None:
            mip_chain(out, image)


def tangents(pos, uv, normals, indices):
    # Vertices are split at UV seams. Area-weight the triangles and keep
    # handedness for mirrored islands. Singular UV faces get a finite fallback.
    a,b,c = indices.reshape(-1,3).T
    e,f = pos[b]-pos[a], pos[c]-pos[a]
    u,v = uv[b]-uv[a], uv[c]-uv[a]
    det = u[:,0]*v[:,1]-u[:,1]*v[:,0]
    scale = np.zeros_like(det)
    np.divide(np.linalg.norm(np.cross(e,f),axis=1),det,out=scale,where=np.abs(det)>1e-10)

    def gather(vec):
        result = np.zeros_like(pos)
        for corner in (a,b,c):
            np.add.at(result, corner, vec * scale[:,None])
        return result

    t = gather(e*v[:,1:]-f*u[:,1:])
    bitangent = gather(f*u[:,:1]-e*v[:,:1])
    n = normals / np.maximum(np.linalg.norm(normals,axis=1,keepdims=True),1e-9)
    t -= n * np.sum(n*t,axis=1,keepdims=True)
    missing = np.linalg.norm(t,axis=1)<1e-8
    t[missing] = np.cross(n[missing], np.eye(3)[np.argmin(abs(n[missing]),axis=1)])
    t /= np.maximum(np.linalg.norm(t,axis=1,keepdims=True),1e-9)
    sign = np.where(np.sum(np.cross(n,t)*bitangent,axis=1)<0,-1,1)
    return (np.column_stack([t,sign])*127).round().astype('i1').tobytes()
