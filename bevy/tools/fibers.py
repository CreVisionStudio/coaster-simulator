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


def textile(color, normal, orm, part):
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
            height = .58*fine+.026*twill
            roughness = .72*roughness+55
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
