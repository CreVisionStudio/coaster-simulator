"""Bake strand and cloth relief in tangent space. No runtime noise shaders."""
import numpy as np
from PIL import Image, ImageFilter


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-8)


def comb(data, male):
    # Cards have overlapping front/back vertices. Align each face normal
    # separately towards its own side of the underlying scalp.
    pos, normal = data[:2]
    center = [0,1.697,.028] if male else [0,1.626,-.046]
    radial = unit((pos-center)*[1.,.65,.82])
    dot = (radial*normal).sum(axis=1,keepdims=True)
    radial = np.where(dot<0,-radial,radial)
    return [pos,unit(.54*normal+.46*radial).astype('f4'),*data[2:]]


def textile(color, normal, orm, part, garment_data=None):
    # Derive relief from each atlas's own strand boundaries and wrinkles.
    hair = part == 'opacity'
    size = (256,256) if hair else normal.size
    sample = color.resize(size, Image.Resampling.LANCZOS)
    value = sample.convert('L')
    fine = (np.asarray(value,dtype='f4') - np.asarray(value.filter(
        ImageFilter.GaussianBlur(1.3)))) / 255
    if hair:
        alpha = np.asarray(sample.getchannel('A'),dtype='f4')/255
        height = fine*1.9 + .24*alpha
        normals = np.zeros((*fine.shape,3),dtype='f4')
        normals[:,:,2] = 1
        roughness = np.clip(151-90*fine,117,178)
    else:
        normals = np.asarray(normal,dtype='f4')[:,:,:3]/127.5-1
        roughness = np.asarray(orm.getchannel('G'),dtype='f4')
        if part == 'body':
            # Low amplitude twill follows UVs; mip filters remove it at distance.
            y,x = np.indices(fine.shape,dtype='f4')
            twill = np.sin((2*x+y)*np.pi/4)*np.cos(y*np.pi/2)
            height = .58*fine
            if garment_data is not None:
                name, data, indices = garment_data
                fabric = WARDROBE[name][0]
                target, gain, _ = FINISH[fabric]
                mask = weave(name,data,indices,size)
                if fabric == 'knit':
                    twill = np.cos(x*np.pi/2 + .6*np.sin(y*np.pi/3))
                height += gain*twill*mask
                mix = np.asarray(Image.fromarray(mask).resize(orm.size, Image.Resampling.BOX))
                roughness += .72*mix*(target-roughness)
        else:
            # Preserve pores, eyebrow and painted scalp detail without
            # exaggerating baked shadows around the mouth and the eyes.
            height = .34*fine
            roughness = .78*roughness+23
    dy,dx = np.gradient(height)
    normals[:,:,0] -= dx
    normals[:,:,1] -= dy
    rgb = ((unit(normals)+1)*127.5).round().clip(0,255).astype('u1')
    relief = Image.fromarray(rgb).convert('RGBA')
    rough = Image.fromarray(roughness.clip(0,255).astype('u1'))
    white = Image.new('L',rough.size,255)
    packed = Image.merge('RGBA',(white,rough,white,white))
    return relief, packed

# Upper garment finish, sleeve extent in bind space (metres), hem above ground.
# Keys are original material IDs, independent of the guest spawn order.
WARDROBE = {
    'f001': ('cotton',.34,.94), 'f002': ('knit',.52,.97),
    'f003': ('jersey',.14,.85), 'f005': ('cotton',.43,.97),
    'f007': ('twill',.54,.95), 'f008': ('jersey',.24,.97),
    'f011': ('knit',.54,1.03), 'f012': ('shell',.53,.96),
    'f019': ('jersey',.26,.96), 'f018': ('cotton',.54,.96),
    'f006': ('jersey',.14,.95), 'm002': ('cotton',.30,.97),
    'm003': ('knit',.56,.95), 'm006': ('shell',.57,.94),
    'm009': ('twill',.57,.96), 'm011': ('knit',.56,.95),
    'm013': ('shell',.54,.95), 'm014': ('cotton',.57,.98),
    'm017': ('jersey',.29,.98), 'm024': ('shell',.57,.96),
    'm001': ('twill',.55,.96), 'm007': ('twill',.56,.97),
    'm010': ('knit',.56,.99), 'm012': ('knit',.56,.95),
    'm019': ('jersey',.29,.97), 'm022': ('shell',.56,.96),
    'm023': ('knit',.57,.92), 'm027': ('jersey',.29,.97),
    'f170': ('uniform',.30,.99), 'm171': ('uniform',.33,.99),
}

# Target roughness, yarn relief and the maximum curvature correction (metres).
FINISH = {
    'cotton': (193,.038,.0017), 'knit': (215,.059,.0026),
    'jersey': (201,.026,.0016), 'twill': (181,.046,.0021),
    'shell': (143,.016,.0028), 'uniform': (177,.032,.0018),
}


def garment(name, xyz):
    fabric, sleeve, hem = WARDROBE[name]
    collar = 1.51 if name.startswith('m') else 1.43
    x,y,_ = xyz.T
    return (abs(x)<sleeve) & (y>hem) & (y<collar) & ((y<collar-.11) | (abs(x)>.083))


def weave(name, data, indices, size):
    from PIL import ImageDraw
    pos, _, uv = data[:3]
    tri = indices.reshape(-1,3)
    chosen = garment(name,pos[tri].mean(axis=1))
    mask = Image.new('L',size)
    draw = ImageDraw.Draw(mask)
    for coords in (uv[tri[chosen]]*size).astype(int):
        draw.polygon(coords.ravel().tolist(),fill=255)
    return np.asarray(mask.filter(ImageFilter.GaussianBlur(1.5)),dtype='f4')/255
