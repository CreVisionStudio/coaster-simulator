"""Pack small linear PBR textures and tangent frames at export time."""
from pathlib import Path
from struct import pack
import numpy as np
from PIL import Image, ImageFilter


def reduce_albedo(image, size):
    # Filter radiance, not display codes. Opaque scanned albedo only:
    # normal and ORM data are already linear, foliage needs alpha weighting.
    levels = np.arange(256, dtype='f4') / 255
    linear = np.where(levels <= .04045, levels / 12.92, ((levels+.055)/1.055)**2.4)
    channels = []
    for channel in image.split()[:3]:
        plane = Image.fromarray(linear[np.asarray(channel)])
        light = np.asarray(plane.resize(size, Image.Resampling.LANCZOS)).clip(0,1)
        srgb = np.where(light <= .0031308, light*12.92, 1.055*light**(1/2.4)-.055)
        channels.append(Image.fromarray(np.rint(srgb*255).astype('u1')))
    return Image.merge('RGB', channels).convert('RGBA')


def mip_chain(out, image, card=False, *, albedo=False):
    coverage = np.mean(np.asarray(image.getchannel('A')) >= 108) if card else 0
    out.write(pack('<3I', *image.size, max(image.size).bit_length()))
    full_size = image.size
    while True:
        # Preserve thin leaves across mip levels without feeding adjusted
        # alpha back into subsequent resizes.
        if card and image.size != full_size and 0 < coverage < 1 and min(image.size) >= 4:
            cutoff = np.quantile(np.asarray(image.getchannel('A')), 1-coverage)
            gain = np.clip(108/max(1.,cutoff), .75, 2.)
            adjusted = image.copy()
            adjusted.putalpha(image.getchannel('A').point(lambda a: a*gain))
            out.write(adjusted.tobytes())
        else:
            out.write(image.tobytes())
        if image.size == (1, 1):
            break
        size = tuple(max(1, n//2) for n in image.size)
        image = reduce_albedo(image, size) if albedo else image.resize(size, Image.Resampling.LANCZOS)


# Use the original photographic scans for close surfaces. The embedded
# Godot texture is limited to 512 px and is also our fallback for exports
# without source images. UVs and detail maps stay registered to the scans.
def texture_limit(name):
    if name.startswith('res://assets/ground/cobble_'):
        return 2048
    if name.startswith(('res://assets/wood/', 'res://assets/foliage/',
                        'res://assets/bark/', 'res://assets/roof/')):
        return 1024
    return 512


def surface_color(folder, name, embedded):
    limit = texture_limit(name)
    if limit == 512 or '_paint' not in name:
        return embedded
    source = (folder / name[6:].replace('_paint', '_color')).resolve()
    if not source.is_relative_to((folder / 'assets').resolve()) or not source.is_file():
        return embedded
    with Image.open(source) as raw:
        image = raw.convert('RGBA')
        image.thumbnail((limit, limit), Image.Resampling.LANCZOS)
    if name.startswith('res://assets/foliage/pinecard_paint'):
        shape_pine(image)
    elif name.startswith('res://assets/foliage/leafcard_paint'):
        image = shade_leaf_cluster(image)
    elif name.startswith('res://assets/wood/'):
        image = timber_grain(image)
    return image


def timber_grain(image):
    # Recover grain at the scale of the canopy boards. Wrap the filter
    # across tile boundaries and limit halos at high-contrast plank joints.
    luma = np.asarray(image.convert('L'))
    padded = Image.fromarray(np.pad(luma, 24, mode='wrap'))
    base = np.asarray(padded.filter(ImageFilter.GaussianBlur(6)), dtype='f4')[24:-24, 24:-24]
    gain = np.clip((luma - base) * .006, -.14, .14) + 1
    pixels = np.array(image)
    pixels[:, :, :3] = np.clip(np.rint(pixels[:, :, :3] * gain[:, :, None]), 0, 255)
    return Image.fromarray(pixels)


def shade_leaf_cluster(image):
    # Estimate how much of the sky is blocked by the neighbouring leaves.
    # Preserve cutout coverage at every mip by leaving alpha untouched.
    radius = min(image.size) / 12
    mask = image.getchannel('A').filter(ImageFilter.GaussianBlur(radius))
    density = np.asarray(mask, dtype='f4') / 255.
    gain = np.clip(1.18 - .29*density, .89, 1.12)
    pixels = np.array(image)
    pixels[:, :, :3] = np.clip(np.rint(pixels[:, :, :3]*gain[:, :, None]), 0, 255)
    return Image.fromarray(pixels)


def bend_leaf_normals(image, coverage=None):
    # Tilt the tangent-space normals away from the cluster centre. The
    # bitangent built by tangents() points along increasing texture V.
    pixels = np.array(image)
    normals = pixels[:, :, :3].astype('f4')/127.5 - 1
    u = (np.arange(image.width, dtype='f4')+.5)/image.width
    v = (np.arange(image.height, dtype='f4')+.5)/image.height
    if coverage is not None:
        # Roll the leaf margins away from each blade, even where several
        # blades point in opposing directions on the same transparent card.
        mask = coverage.resize(image.size, Image.Resampling.LANCZOS)
        mask = np.asarray(mask.filter(ImageFilter.GaussianBlur(1.4)), dtype='f4')/255
        padded = np.pad(mask, 1, mode='edge')
        normals[:, :, 0] += .57*(padded[1:-1,:-2]-padded[1:-1,2:])
        normals[:, :, 1] += .57*(padded[:-2,1:-1]-padded[2:,1:-1])
    normals[:, :, 0] += .78*(u-.5)
    normals[:, :, 1] += .78*(v[:, None]-.5)
    normals /= np.maximum(np.linalg.norm(normals, axis=2, keepdims=True), 1e-6)
    pixels[:, :, :3] = np.rint((normals+1)*127.5)
    return Image.fromarray(pixels)


def shape_pine(image):
    """Feather the margins of the narrow UV islands on the conifer boughs."""
    w, h = image.size
    v, u = (np.indices((h, w), dtype='f4') + .5) / np.array([h, w], 'f4')[:, None, None]
    x = np.abs(u - .5)
    # Tip at v=0, stem at v=1. Keep the central twig and the attachment.
    span = np.interp(v, [0, .18, .33, .50, .70, .86, 1],
                      [.015, .16, .225, .37, .35, .18, .07])
    side = np.sign(u - .5)
    phase = 2*np.pi*(13*(v + .53*x + .42*x*x) + .19*side)
    sprays = np.sin(phase + .58*np.sin(phase*.37))
    needles = np.sin(phase*5.2 + side + 120*x)
    reach = .76 + .21*sprays + .082*needles + .07*np.sin(71*v)
    edge = np.clip((span*reach - x)*w + .5, 0, 1)
    alpha = np.asarray(image.getchannel('A'))
    image.putalpha(Image.fromarray(np.rint(alpha*edge).astype('u1')))


def ground_relief(normal, ao, stone):
    """Recover mortar lips and grass clumps lost when downsampling scans."""
    n = np.asarray(normal.convert('RGB'),dtype='f4')/127.5-1
    field = np.asarray(ao.convert('L').resize(normal.size),dtype='f4')/255
    # Central differences wrap at the tile boundaries. Infer the source
    # normal map's green-channel convention from the measured slopes.
    for channel,axis in enumerate((1,0)):
        slope = np.zeros_like(field)
        for radius,weight in ((1,.72),(3,.28)):
            slope += weight*(np.roll(field,radius,axis)-np.roll(field,-radius,axis))
        if (slope*n[:,:,channel]).sum() < 0:
            slope *= -1
        n[:,:,channel] *= 1.24 if stone else 1.12
        n[:,:,channel] += np.clip(slope,-.32,.32)*(.83 if stone else .35)
    n[:,:,2] = np.maximum(n[:,:,2],.12)
    n /= np.linalg.norm(n,axis=2,keepdims=True)
    return Image.fromarray(np.rint((n+1)*127.5).astype('u1')).convert('RGBA')


def companions(folder, name):
    # Limit lookups to the source material's sibling files in the export.
    if not name.startswith('res://assets/') or not ("_color" in name or "_paint" in name):
        return None, None
    path = (folder / name[6:]).resolve()
    if not path.is_relative_to((folder/'assets').resolve()):
        return None, None

    def sibling(kind):
        file = path.with_name(path.name.replace("_color" if "_color" in path.name else "_paint", '_'+kind))
        if file.suffix == '.png' and not file.is_file():
            file = file.with_suffix('.jpg')
        if not file.is_file():
            return None
        with Image.open(file) as src:
            limit = min(texture_limit(name), 1024)
            src.thumbnail((limit, limit), Image.Resampling.LANCZOS)
            return src.convert('RGBA')

    normal = sibling('normal')
    if normal is not None and name.startswith('res://assets/foliage/leafcard_paint'):
        coverage = None
        if path.is_file():
            with Image.open(path) as card:
                coverage = card.convert('RGBA').getchannel('A')
        normal = bend_leaf_normals(normal, coverage)
    rough = sibling('rough')
    ao = sibling('ao')
    if rough is None and ao is None:
        return normal, None
    size = (rough or ao).size
    white = Image.new('L', size, 255)
    occlusion = ao.convert('L').resize(size) if ao else white
    # Preserve the scalar finish and attenuate only local highlights.
    gloss = rough.convert('L').point(lambda v: 155+v*.39) if rough else white
    if name.startswith('res://assets/ground/') and ao is not None:
        # Porous seams trap light and scatter reflections. Keep the exposed
        # stone finish and a floor under the darkest scanned cracks.
        if normal is not None and path.stem.startswith(('cobble_', 'grass_', 'paving_', 'gravel_', 'dirt_')):
            normal = ground_relief(normal, ao, path.stem.startswith(('cobble_', 'paving_')))
        cavity = occlusion
        occlusion = cavity.point(lambda v: v*(.58+.42*v/255))
        if rough and path.stem.startswith(('cobble_', 'paving_')):
            # Foot traffic polishes the raised faces. Retain measured
            # grain and leave occluded, sandy joints matte.
            exposed = np.asarray(cavity, dtype='f4')/255
            scan = np.asarray(gloss, dtype='f4')
            worn = scan - 22*exposed**6
            gloss = Image.fromarray(np.rint(np.maximum(worn, 155)).astype('u1'))
        gloss = Image.composite(gloss, white, cavity)
    # The iron scan separates oxidised recesses from exposed metal.
    # Use the existing linear blue channel without another texture fetch.
    metal = sibling('metal') if name.startswith('res://assets/metal/') else None
    metalness = metal.convert('L').resize(size) if metal else white
    if rough and name.startswith('res://assets/metal/'):
        # The green channel multiplies the material's scalar roughness.
        # Expand the narrow contrast of the brass scan, and let grime
        # scatter reflections where the iron scan loses conductivity.
        scan = np.asarray(rough.convert('L'), dtype='f4')
        if path.stem.startswith('brass_'):
            gloss = Image.fromarray(np.rint(182+49*np.tanh((scan-23)/5)).astype('u1'))
        elif path.stem.startswith('rail_'):
            # Polished steel ridges stay bright, pitted valleys get duller.
            pits = np.clip((172-np.asarray(occlusion,dtype='f4'))/50,0,1)
            finish = 167 + .64*(scan-65) + 44*pits
            gloss = Image.fromarray(np.rint(finish.clip(139,255)).astype('u1'))
        elif path.stem.startswith('iron_'):
            exposed = np.asarray(metalness,dtype='f4')/255
            finish = (230+.095*scan)*(1-exposed) + (130+.47*scan)*exposed
            gloss = Image.fromarray(np.rint(finish).astype('u1'))
    return normal, Image.merge('RGBA', (occlusion, gloss, metalness, white))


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


def curve_normals(points, normals):
    """Blend faceted arcs at shared vertices, protecting creases and sheet backs."""
    keys = np.rint(points * 100000).astype('<i4').view('V12').ravel()
    unique, index, counts = np.unique(keys, return_inverse=True, return_counts=True)
    index = index.ravel()
    n = normals.astype('f4') / 127.
    total = np.zeros((len(unique),3), dtype='f4')
    np.add.at(total, index, n)
    mean = total / np.maximum(np.linalg.norm(total,axis=1,keepdims=True),1e-8)
    alignment = np.sum(mean[index]*n,axis=1)
    worst = np.ones(len(unique),dtype='f4')
    np.minimum.at(worst,index,alignment)
    # Reject the full group if any side diverges by over 24 degrees.
    allowed = (counts>1) & (worst>0.914) & (worst<0.99999)
    select = allowed[index]
    result = normals.copy()
    result[select] = (mean[index[select]]*127).round().astype('i1')
    return result


def palm_frond(source, size=512):
    """Bake PALM_FROND_SHADER's feather profile in local frond UVs."""
    def smooth(a, b, x):
        v = np.clip((x-a)/(b-a), 0, 1)
        return v*v*(3-2*v)

    def random(k):
        return np.mod(np.sin(k*127.1)*43758.5453, 1.)

    # Supersample the narrow rachis and individual leaflet tips.
    v,u = (np.indices((size*2, size*2), dtype='f4')+.5)/(2*size)
    d = np.abs(v-.5)
    # Offset the two ranks and arc the leaflets towards the tip. Warp
    # the continuous coordinate before splitting it into blades so that
    # neighbouring blades cannot cross or split at a random boundary.
    side = np.where(v > .5, 1., -1.)
    sweep = u - d*(.08+.18*u) - .21*d*d
    along = sweep*26 + .21*side
    along += .16*np.sin(1.79*along+side) + .09*np.sin(.81*along-2*side)
    # Bend neighbouring leaflets together in uneven groups. Keep the
    # phase continuous so individual blades stay attached to the rib.
    along += d*(1.06*np.sin(.79*along+side) + .39*np.sin(1.31*along-2*side))
    k = np.floor(along)
    f = along-k
    h = random(k+(v>.5)*17.)
    h2 = random(k*1.7+np.where(v>.5,41.,3.))
    profile = np.maximum(0,np.sin(np.pi*np.clip((u-.02)/.98,0,1)))**.60
    width = .5*profile*(.72+.28*h)*np.where(h>.96,.45,1.)
    edge = d/np.maximum(width,.001)
    # Keep the midvein centred as the blade narrows on both sides.
    duty = (.85-.17*h2)*(1.-.22*smooth(.72,1.,u))
    # Some overlapping bases form a solid silhouette, while the wider
    # splits between groups remain readable against a bright sky.
    group = random(np.floor((k+side)/3.)+side*12.)
    duty += (.34*group-.10)*(1.-smooth(.22,.75,edge))
    duty *= 1.-.91*smooth(.48,.99,edge)
    across = (f-.5)/duty
    rib = d < .023-.016*u
    alpha = rib | ((np.abs(across)<.5) & (edge<.98))
    x = ((u*2.6+.13)*source.width).astype(int)%source.width
    y = ((v*1.4+.47)*source.height).astype(int)%source.height
    rgb = np.asarray(source)[y,x,:3].astype('f4')
    vein = np.exp(-95*across**2)
    fold = .12*np.tanh(11*across)*side
    shade = (.94+.31*vein+fold)*(.86+.24*h2)*(.76+.32*u)
    rgb *= np.sqrt(shade[:,:,None])
    rgb[rib] = rgb[rib]*.5 + np.array([85.,88.,28.])
    result = np.dstack([rgb.clip(0,255),alpha*255]).astype('u1')
    return Image.fromarray(result).resize((size,size), Image.Resampling.LANCZOS)
