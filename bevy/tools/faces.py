"""Facial surfaces in millimetres, registered to the Rocketbox skin atlas."""
import numpy as np

# width %, jaw %, chin depth, cheek relief, bridge, tip, nose width,
# lip volume, brow relief, mouth corner lift, lateral tip offset (mm).
PROFILES = {
    'f001': (98,94,1,2,0,22,7,3,1,1,-0.6),
    'f002': (101,98,2,1,2,23,8,2,2,0,0.4),
    'f003': (103,96,-1,3,-1,17,9,4,1,1,0.3),
    'f005': (97,103,3,1,2,22,7,2,3,-1,-0.8),
    'f007': (102,101,0,3,1,20,8,3,0,2,0.6),
    'f008': (100,93,2,2,1,19,7,4,1,0,-0.4),
    'f011': (96,96,-1,1,-2,15,8,4,0,1,0.7),
    'f012': (104,99,1,2,-1,18,9,3,3,-1,-0.3),
    'f019': (99,104,0,1,0,21,8,2,2,1,0.2),
    'f018': (103,95,3,3,3,24,7,3,1,0,-0.7),
    'f006': (97,98,-2,2,1,20,8,2,1,1,0.8),
    'm002': (100,102,2,2,1,26,9,3,3,0,-0.4),
    'm003': (97,105,4,1,2,24,8,4,2,-1,0.7),
    'm006': (104,106,5,3,3,25,10,5,4,0,1.1),
    'm009': (101,98,1,2,-1,21,9,3,2,1,-0.6),
    'm011': (98,96,-2,1,1,22,8,2,3,-1,0.2),
    'm013': (102,104,1,3,2,23,9,3,1,0,-1.0),
    'm014': (103,101,3,2,3,27,8,4,4,1,0.5),
    'm017': (97,94,-2,1,-2,18,10,4,1,1,0.8),
    'm024': (101,100,-1,3,-2,17,11,3,2,0,-0.2),
    'm001': (99,105,0,1,1,22,8,3,3,-1,1.2),
    'm007': (104,102,3,3,-1,19,10,5,2,1,-0.8),
    'm010': (98,99,0,2,3,26,8,2,4,0,0.6),
    'm012': (102,95,1,1,1,23,9,3,3,2,-0.3),
    'm019': (100,103,3,2,2,24,8,4,1,-1,0.9),
    'm022': (96,97,-3,2,0,20,9,2,2,0,-0.9),
    'm023': (105,105,2,4,1,25,11,5,3,1,0.4),
    'm027': (99,96,-2,1,0,21,8,2,1,-1,0.5),
    'f170': (100,101,0,2,1,21,7,3,2,0,-0.2),
    'm171': (102,106,3,1,3,23,9,3,4,-1,0.3),
}


def ramp(t):
    t = np.clip(t, 0, 1)
    return t*t*(3-2*t)


def surface(name, uv):
    width, jaw, chin, cheek, bridge, tip, breadth, lips, brow, smile, lean = PROFILES[name]
    male = name.startswith('m')
    u, v = uv.T * 256
    x = u - 128
    a = abs(x)
    def bell(center, spread, t=v):
        return np.exp(-((t-center)/spread)**2)
    # Temple-to-jaw cross sections. The two rigs have different head origins.
    jaw_mix = ramp((v-89)/29)
    scale = (width+(jaw-width)*jaw_mix)*.01
    side = (2.18 if male else 2.06)*x*scale*(1-.00019*a*a)
    side *= 1-.18*ramp((v-98)/26)
    y = (1649 if male else 1579) - (2.19 if male else 2.02)*(v-88)
    y += (a/32)**2 * (3+6*jaw_mix) + smile*bell(103,5)*bell(11,4,a)
    # Forehead, orbital shelf, zygoma and jaw.
    z = (122 if male else 51) - (.019+.004*jaw_mix)*a*a
    z += 4*bell(55,13) + brow*bell(64,5)*bell(16,12,a)
    z -= 6*bell(72,5)*bell(17,8,a)
    z += (3+cheek)*bell(83,10)*bell(21,9,a)
    z += (3+chin)*bell(117,6)*bell(0,12,a)
    # Dorsum, nasal tip, alae, nostril grooves and philtrum.
    nx = x-lean*bell(88,10)
    z += (11+bridge)*bell(81,11)*bell(0,breadth*.54,nx)
    z += (tip-7)*bell(88,4.6)*bell(0,breadth*.64,nx)
    z += 8*bell(90,3.1)*bell(breadth*.78,2.8,abs(nx))
    z -= 3*bell(92,1.2)*bell(breadth*.57,1.9,abs(nx))
    z -= 1.2*bell(96,2.4)*bell(0,1.3,a)
    # Separate vermilion rolls and the crease below the lower lip.
    z += 5*bell(101,11)*bell(0,13,a)
    z += lips*(bell(100,1.8)+bell(106,2.2))*bell(0,9,a)
    z -= 2*bell(111,2)*bell(0,8,a)
    return np.column_stack((side,y,z))*.001


def rebuild(name, data, indices):
    """Sample a new facial shell. Keep the eyelid, lip and scalp attachment loops."""
    p, n, uv, joints, weights = data
    triangles = indices.reshape(-1, 3)
    u, v = uv.T * 256
    x = abs(u-128)
    front = (p[:,2] > (.068 if name[0]=='m' else -.006))
    mask = front & (x < 39) & (v > 42) & (v < 128)
    # New dual mesh. Replace original edges by connections between neighbouring
    # cell centres whenever the new diagonal lies inside the UV quadrilateral.
    use = mask[triangles].all(axis=1)
    patch = triangles[use]
    centers = np.arange(len(p), len(p)+len(patch))
    tex = np.vstack((uv, uv[patch].mean(axis=1)))
    edges = {}
    result = []
    def area(i, j, k):
        a, b = tex[j]-tex[i], tex[k]-tex[i]
        return a[0]*b[1]-a[1]*b[0]
    for (a,b,c), mid in zip(patch, centers):
        for i,j in ((a,b),(b,c),(c,a)):
            if (j,i) not in edges:
                edges[i,j] = mid
                continue
            other = edges.pop((j,i))
            sign = np.sign(area(i,j,mid))
            if min(area(i,other,mid)*sign, area(j,mid,other)*sign) > 1e-7:
                result.extend(((i,other,mid),(j,mid,other)))
            else:
                result.extend(((i,j,mid),(j,i,other)))
    result.extend((i,j,k) for (i,j),k in edges.items())
    tri = np.vstack((triangles[~use],result)).astype('<u4')
    # Keep original weights along seams and interpolate new rig bindings.
    blend = np.zeros((len(patch),max(4,int(joints.max())+1)),dtype='f4')
    for col in patch.T:
        np.add.at(blend,(np.arange(len(col))[:,None],joints[col]),weights[col])
    bones = np.argsort(-blend,axis=1)[:,:4]
    w = np.take_along_axis(blend,bones,axis=1)
    w /= w.sum(axis=1,keepdims=True)
    base = np.vstack((p,p[patch].mean(axis=1)))
    normal = np.vstack((n,n[patch].mean(axis=1)))
    u,v = tex.T*256
    a = abs(u-128)
    strength = ramp((39-a)/14)*ramp((v-42)/16)*ramp((128-v)/13)
    strength *= ramp(np.hypot((a-17)/10,(v-72)/5)-.84)
    strength *= ramp(np.hypot(a/11,(v-103)/2.3)-.91)
    strength[:len(p)] *= mask
    target = surface(name,tex)
    pos = base+(target-base)*strength[:,None]
    i,j,k = tri.T
    cross = np.cross(pos[j]-pos[i],pos[k]-pos[i])
    smooth = np.zeros_like(pos)
    for col in tri.T:
        np.add.at(smooth,col,cross)
    smooth /= np.maximum(1e-12,np.linalg.norm(smooth,axis=1,keepdims=True))
    t = np.minimum(1,strength*3)[:,None]
    normal = normal*(1-t)+smooth*t
    normal /= np.maximum(1e-12,np.linalg.norm(normal,axis=1,keepdims=True))
    return [pos.astype('f4'),normal.astype('f4'),tex,np.vstack((joints,bones)),
            np.vstack((weights,w))],tri.ravel()
