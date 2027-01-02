"""Batch rigid geometry by part and material. Build mip levels once, offline."""
from collections import defaultdict
from pathlib import Path
from struct import pack, unpack
from io import BytesIO
import sys
from itertools import chain
import numpy as np
from PIL import Image
from surfaces import surface_color, palm_frond, curve_normals, companions, detail, mip_chain, tangents


def twist_pines(packed, indices):
    """Roll drooping sprays around their stems without extra triangles."""
    pos = packed[0].view('<f4').copy()
    uv = packed[2].view('<f4')
    u, v = uv.T
    # Anchor each root. Keep the displaced edge within the natural
    # spread of the bough and vary the curl with its world position.
    phase = pos[:,0]*1.3 + pos[:,2]*.8
    tip = np.clip(1-v, 0, 1)
    roll = .17*np.sin(phase+v*3.7) + .08*np.cos(phase*.6)
    pos[:,1] += (2*u-1)*tip*roll - .14*tip*(2*u-1)**2
    colors = packed[3].copy()
    gain = .76 + .34*tip + .06*np.sin(phase*2)
    colors[:,:3] = np.rint(colors[:,:3]*gain[:,None]).clip(0,255).astype('u1')
    # Preserve the authored facing on two-sided cards.
    return foliage_normals(packed, indices, pos, colors)


def drape_palms(packed, indices):
    """Flex both ranks of leaflets around the fixed central rachis."""
    pos = packed[0].view('<f4').copy()
    u, v = packed[2].view('<f4').T
    side = 2*v-1
    # World-space phase keeps neighbouring fronds out of sync. The stem
    # and the entire first row keep their authored positions.
    phase = pos[:,0]*1.17 + pos[:,2]*.83 + pos[:,1]*.64
    flex = np.sin(np.pi*u*.86)*side
    curl = .18*np.sin(phase+5*u) + .07*np.cos(phase*1.7-11*u)
    pos[:,1] += flex*(curl-.26*side)
    colors = packed[3].copy()
    gain = 1 + flex*(.09*np.sin(phase+3*u) - .12*side)
    colors[:,:3] = np.rint(colors[:,:3]*gain[:,None]).clip(0,255).astype('u1')
    return foliage_normals(packed, indices, pos, colors)


def foliage_normals(packed, indices, pos, colors):
    ref = packed[1].view('i1').astype('f4')
    a,b,c = indices.reshape(-1,3).T
    face = np.cross(pos[b]-pos[a], pos[c]-pos[a])
    normals = np.zeros_like(pos)
    for i in (a,b,c):
        sign = np.where((ref[i]*face).sum(axis=1)<0, -1., 1.)
        np.add.at(normals,i,face*sign[:,None])
    length = np.linalg.norm(normals,axis=1,keepdims=True)
    normals = np.divide(normals,length,out=ref/127,where=length>1.e-7)
    return [pos.view('u1'),np.rint(normals*127).astype('i1').view('u1'),packed[2],colors]


def crown_tips(packed, indices):
    """Fork selected broadleaf sprays at their midribs, above shrub height."""
    if indices.size % 6:
        return packed, indices
    pos = packed[0].view('<f4')
    uv = packed[2].view('<f4')
    a,b,c,d,e,f = indices.reshape(-1,6).T
    # Each atlas patch runs from V=1 at the base to V=0 at its tip.
    valid = ((b == d) & (c == f) & (uv[a,1] > .95) & (uv[c,1] > .95)
             & (uv[b,1] < .05) & (uv[e,1] < .05))
    cards = np.stack([c,b,a,e],axis=1)[valid]
    root = .5*(pos[cards[:,0]]+pos[cards[:,2]])
    end = .5*(pos[cards[:,1]]+pos[cards[:,3]])
    axis = end-root
    phase = root @ [3.61,1.79,5.13]
    use = ((root[:,1] > 2.) & (np.linalg.norm(axis,axis=1) > .42)
           & (np.cos(phase) > .16))
    if not use.any():
        return packed, indices
    cards = cards[use]
    phase = phase[use]
    joint = root[use]+axis[use]*.67
    angle = np.sign(np.sin(phase))*(.49+.42*np.cos(phase))
    delta = (pos[cards]-root[use,None,:])*(.46+.16*np.sin(phase*3))[:,None,None]
    x,y,z = delta.transpose(2,0,1)
    cs,sn = np.cos(angle)[:,None],np.sin(angle)[:,None]
    spray = np.stack([x*cs-z*sn,y,z*cs+x*sn],axis=2)
    spray[:,[1,3],1] += (.14*np.sin(phase*2)-.06)[:,None]
    tips = (joint[:,None,:]+spray).reshape(-1,3).astype('<f4')
    colors = packed[3][cards].copy()
    gain = np.array([.74,1.19,.74,1.19])[None,:,None]*[1.1,1.,.91]
    colors[:,:,:3] = np.rint(colors[:,:,:3]*gain).clip(0,255).astype('u1')
    ids = np.arange(len(tips),dtype='<u4').reshape(-1,4)[:,[2,1,0,1,3,0]]
    normals = packed[1][cards.ravel()]
    extra = [tips.view('u1'), normals, packed[2][cards.ravel()],colors.reshape(-1,4)]
    extra = foliage_normals(extra, ids, tips, extra[3])
    return ([np.vstack([stream,new]) for stream,new in zip(packed,extra)],
            np.concatenate([indices.ravel(),ids.ravel()+np.uint32(len(pos))]))


def pine_sprays(packed, indices):
    """Fill gaps between pine boughs with short, arched secondary sprays."""
    pos = packed[0].view('<f4')
    uv = packed[2].view('<f4')
    faces = indices.reshape(-1, 3)
    # Each disconnected UV island follows a single original bough.
    labels = np.arange(len(pos))
    while True:
        old = labels.copy()
        np.minimum.at(labels, faces, labels[faces].min(axis=1)[:, None])
        labels = labels[labels]
        if np.array_equal(old, labels):
            break
    extra = []
    for island in np.split(labels.argsort(), np.cumsum(np.unique(labels, return_counts=True)[1])[:-1]):
        v = uv[island, 1]
        if v.min() > .05 or v.max() < .95:
            continue
        root = pos[island[v > .95]].mean(axis=0)
        tip = pos[island[v < .05]].mean(axis=0)
        x,y,z = tip-root
        reach = np.hypot(x,z)
        if reach < .36:
            continue
        angle = .47 + .18*np.sin(root @ [2.,3.,7.])
        c,s = np.cos(angle),np.sin(angle)
        delta = np.array([.84*(x*c-z*s), .57*y, .84*(x*s+z*c)])
        side = np.array([-delta[2], 0., delta[0]])*.29
        centers = root + np.array([0.,.48,1.])[:,None]*delta
        centers[1,1] += .09*reach
        points = (centers[:,None,:]+np.array([-1,1])[:,None]*side).reshape(-1,3)
        normal = np.cross(side, delta)
        normal /= np.linalg.norm(normal)
        extra.append((points, normal, packed[3][island[0]]))
    if not extra:
        return packed, indices
    points,normals,colors = map(np.asarray, zip(*extra))
    add = [points.reshape(-1,3).astype('<f4').view('u1'),
           np.repeat(np.rint(127*normals).astype('i1').view('u1'),6,axis=0),
           np.tile(np.array([[u,v] for v in (1.,.52,0.) for u in (.16,.84)],'<f4'),
                   (len(extra),1)).view('u1'),
           np.repeat(colors,6,axis=0)]
    tris = np.arange(len(extra))[:,None]*6 + len(pos) + [0,1,2,2,1,3,2,3,4,4,3,5]
    return [np.vstack(pair) for pair in zip(packed,add)], np.append(indices,tris.astype('<u4'))


def window_atlas():
    """Sixteen rooms with equal texel density and a shared mip chain."""
    y,x = (np.indices((128,128), dtype='f4')+.5)/128
    edge = np.minimum.reduce([x,1-x,y,1-y])
    rows = []
    for row in range(4):
        bays = []
        for col in range(4):
            # Blue sky and the broken silhouette of the opposite roofline.
            horizon = .58+.04*row+.09*np.floor(np.sin((x+row)*8+col))
            sky = (.37+.58*(1-y)**1.4)[...,None]*[186,222,255]
            sky *= np.where(y>horizon,.57,1.)[...,None]
            room = np.full_like(sky,[58,61,65])
            if row == 0:
                slats = (.78+.22*(y*16%1))[...,None]*[247,228,200]
                room = np.where((y<(.19+.22*col))[...,None],slats,room)
            elif row == 1:
                fold = (.75+.24*np.cos(66*x+col))[...,None]*[245,209,158]
                opening = abs(x-.41-.055*col)<(.1+.065*col+.06*y)
                room = np.where(opening[...,None],room,fold)
            elif row == 2:
                # A warm interior behind a recessed crossbar.
                halo = np.exp(-6*(x-.23-.18*col)**2-5*(y-.26)**2)
                room += halo[...,None]*[191,132,63]
                room[(y>.74)&(x<.42+.1*col)] *= .34
            else:
                room *= .64+.23*col
            # A recessed pane has a shaded upper reveal and a bright sill.
            # Reflected cloud streaks break up the skyline at grazing angles.
            streak = np.exp(-((y-.17-.045*np.cos(5*x+col)-.07*row)/.071)**2)
            sky += streak[...,None]*[58,47,31]
            if row == 3:
                # Shelf, books and a plant behind the darker office glass.
                shelf = (.72 < y) & (y < .78)
                books = (x < .38) & (y < .72) & (y > .51+.08*np.sin(np.floor(x*18)))
                room[shelf | books] *= .32
                pot = (abs(x-.73)<.065+.07*(.72-y)) & (y>.6) & (y<.72)
                leaves = ((x-.73)**2 + (y-.53)**2 < .012+.004*np.cos(61*x))
                room[pot | leaves] *= [.35,.46,.27]
            reflect = .29+.38*(1-y)**2
            glass = reflect[...,None]*sky+(1-reflect[...,None])*room
            glass *= (.76+.24*np.clip((y-.035)/.19,0,1))[...,None]
            if row >= 2:
                glass[abs(x-.35-.1*col)<.016] *= .31
            if row == 2:
                glass[abs(y-.32)<.014] *= .38
            glass *= (.42+.58*np.clip((edge-.035)/.115,0,1))[...,None]
            glass[edge<.031] = [36,41,46]
            glass[(y>.96)&(edge>.012)] = [182,183,169]
            bays.append(glass)
        rows.append(np.hstack(bays))
    return Image.fromarray(np.rint(np.vstack(rows)).clip(0,255).astype('u1')).convert('RGBA')


def pane_transmission(colors):
    # The atlas already carries sky and interior shading. Lift the
    # linear RGB floor so darker panes retain detail after multiplication.
    out = colors.copy()
    out[:, :3] = np.minimum(255, 48 + colors[:, :3].astype('u2')*2)
    return out


def window_uv(positions, normals):
    # city.inc exports one box per pane. Keep its faces registered to
    # the same variant even on rotated facades.
    points = positions.reshape(-1, 24, 3)
    center = points.mean(axis=1)
    # Decouple neighbouring bays even on perfectly regular grids.
    cell = np.rint(center*8).astype(np.int64)
    code = cell @ [73856093,19349663,83492791]
    bay = (code ^ (code >> 9) ^ (code >> 17)) % 16
    offset = np.stack([bay%4,bay//4],axis=-1)
    # BoxMesh interleaves opposite faces. Group by packed normal,
    # independent of the vertex ordering within each pane.
    n = normals.reshape(points.shape)
    local = points - center[:,None,:]
    horizontal = local[...,0]*n[...,2] - local[...,2]*n[...,0]
    coords = np.stack([horizontal, -local[...,1]], axis=-1)
    same = (n[:,:,None,:] == n[:,None,:,:]).all(axis=3)
    extent = np.where(same[:,:,:,None], abs(coords[:,None,:,:]), 0).max(axis=2)
    coords = .5 + .49 * coords / np.maximum(extent, 1.e-5)
    return ((offset[:,None,:]+coords)*.25).reshape(-1,2).astype('<f4')


def verge_understory():
    """Low, wind-swept drifts around the existing shrub groups."""
    rng = np.random.default_rng(243)
    for p, *_ in perimeter_shrubs():
        # Follow the actual outer branches. Keep a gap at the inner
        # boundary so no new plants enter a playable area.
        roots = p[::4, (0, 2)]
        anchors = roots[rng.integers(len(roots), size=44)]
        centers = anchors + rng.normal(size=anchors.shape)*[1.85, .93]
        centers = centers[(centers[:,1] < -58.8) | (centers[:,1] > 36)]
        count = 10
        stem = np.repeat(centers, count, axis=0)
        x, z = stem.T
        h = np.repeat(rng.uniform(.52, 1.26, len(centers)), count)
        angle = np.arange(len(h))*2.39996 + np.sin(x)
        reach = rng.uniform(.3, .97, len(h))
        along = np.stack([np.cos(angle), np.zeros_like(x), np.sin(angle)], axis=1)
        across = np.stack([-np.sin(angle), np.zeros_like(x), np.cos(angle)], axis=1)
        base = np.stack([x, -.09*np.ones_like(x), z], axis=1)
        tip = base + along*(h*reach)[:,None]
        tip[:,0] += .17*h
        tip[:,1] = .48 + h*(.85-.54*reach)
        width = across*(.34*h)[:,None]
        verts = np.stack([base-width, tip+width, base+width, tip-width], axis=1)
        normal = np.cross(across, tip-base)
        normal /= np.linalg.norm(normal, axis=1, keepdims=True)
        # Ground shade into brighter tips, warm patches on exposed banks.
        warm = .5+.5*np.sin(.73*x+.34*z)
        color = np.stack([132+88*warm, 192+43*warm, 86+18*warm], axis=1)
        rgb = (color[:,None,:]*np.array([.39,1,.39,1])[None,:,None]).reshape(-1,3)
        rgba = np.column_stack([rgb, np.full(len(rgb),255)])
        uv = np.tile([[.04,1],[.96,0],[.96,1],[.04,0]], (len(h),1))
        idx = (np.arange(len(h))[:,None]*4+[2,1,0,1,3,0]).reshape(-1,3)
        yield (verts.reshape(-1,3).astype('<f4'), np.repeat(normal,4,axis=0),
               uv.astype('<f4'), rgba.round().astype('u1'), idx.astype('<u4'))


def perimeter_shrubs():
    """Clumps along the two distant verges, outside both walkable parks."""
    rng = np.random.default_rng(227)
    for side in (-1, 1):
        for patch, x in enumerate(np.r_[np.arange(-76,77,8),np.arange(-70,71,14)]):
            if rng.random() < .23:
                continue
            near = patch >= 20
            x += rng.uniform(-3,3)
            if side < 0:
                z = rng.uniform(-77,-65) if near else rng.uniform(-92,-78)
            else:
                z = rng.uniform(43,48) if near else rng.uniform(49,58)
            # A few taller crowns with lower, warmer growth around them.
            n = int(rng.integers(5,11))
            offsets = rng.uniform(-1,1,(n,2))
            centers = offsets*[rng.uniform(3,6),2.4]+[x,z]
            centers[:,1] += 2.6*offsets[:,0]
            height = rng.uniform(1.7,4.0)*(1-.52*np.abs(offsets[:,0]))
            if near:
                height *= .52
            hue = rng.uniform(.65,1.1)
            # Each bush fans out from buried roots into overlapping sprays.
            count = 27
            h = np.repeat(height,count)
            az = np.arange(len(h))*2.399963
            reach = rng.uniform(.1,.96,len(h))
            radial = np.column_stack((np.cos(az),np.zeros_like(h),np.sin(az)))
            lateral = np.column_stack((-np.sin(az),np.zeros_like(h),np.cos(az)))
            stem = np.repeat(centers,count,axis=0)
            base = np.column_stack((stem[:,0],np.full_like(h,-.13),stem[:,1]))
            spread = (.22+.46*reach)*h
            tip = base+radial*spread[:,None]
            tip[:,1] = .38+h*(1-.52*reach**2)*rng.uniform(.8,1.08,len(h))
            wide = lateral*(h*rng.uniform(.21,.38,len(h)))[:,None]
            foot = base+.36*radial*spread[:,None]
            # Same diagonal and UV direction as the broadleaf atlas.
            p = np.stack([foot-wide,tip+wide,foot+wide,tip-wide],axis=1)
            normal = np.cross(lateral,tip-foot)
            normal /= np.linalg.norm(normal,axis=1,keepdims=True)
            uv = np.tile([[.04,1],[.96,0],[.96,1],[.04,0]], (len(h),1))
            tone = rng.uniform(.84,1.,len(h))[:,None]*[184*hue,255,123]
            rgb = np.repeat(tone,4,axis=0)*np.tile([.58,1,.58,1],len(h))[:,None]
            color = np.column_stack((rgb,np.full(len(rgb),255)))
            idx = (np.arange(len(h))[:,None]*4+[2,1,0,1,3,0]).reshape(-1,3)
            yield (p.reshape(-1,3).astype('<f4'), np.repeat(normal,4,axis=0),
                   uv.astype('<f4'), color.round().astype('u1'), idx.astype('<u4'))


def bench_supports(packed, indices):
    """Extend the promenade's iron pedestals up behind both timber slats."""
    pos = packed[0].view('<f4')
    # Fixed benches in _build_park face -Z after their PI rotation.
    # Player-placed benches already include the fittings in props.inc.
    candidates = np.flatnonzero((abs(pos[:,2]-25.6)<.276) &
                                (abs(pos[:,1]-.23)<.231))
    if len(candidates)<24:
        return packed, indices
    faces = indices.reshape(-1,3)
    pieces = []
    for start in candidates[np.r_[True,np.diff(candidates)>1]]:
        while start+24<=len(pos):
            sl = slice(start,start+24)
            box = pos[sl]
            center = (box.max(0)+box.min(0))*.5
            if not (np.allclose(np.ptp(box,axis=0),[.08,.46,.55],atol=1e-4)
                    and abs(center[2]-25.6)<.001 and abs(center[1]-.23)<.001):
                break
            local = faces[(faces>=start).all(1)&(faces<start+24).all(1)]-start
            if len(local)!=12:
                break
            # Lean matches the 50 mm setback per 240 mm between slat centres.
            a = -np.arctan2(.05,.24)
            c,s = np.cos(a),np.sin(a)
            rot = np.array([[1,0,0],[0,c,-s],[0,s,c]])
            for height,width,depth,level,offset in [
                    (.74,.069,.078,.73,-.054),
                    (.16,.095,.102,.45,-.046)]:
                origin = center+[0,level-.23,-.30-(level-.78)*.05/.24+offset]
                xyz = (box-center)*[width/.08,height/.46,depth/.55] @ rot.T+origin
                normals = packed[1][sl].view('i1') @ rot.T
                data = [xyz.astype('<f4').view('u1'),normals.round().astype('i1').view('u1'),
                        packed[2][sl],packed[3][sl]]
                pieces.append((data,local))
            start += 24
    if not pieces:
        return packed, indices
    streams = [np.vstack([src]+[part[j] for part,_ in pieces]) for j,src in enumerate(packed)]
    extra = [idx+len(pos)+24*j for j,(_,idx) in enumerate(pieces)]
    return streams, np.vstack([faces]+extra).astype('<u4').ravel()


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


def align_solid_faces(positions, normals, indices):
    """Repair opaque triangles only when every vertex confirms the back face."""
    triangles = indices.reshape(-1, 3)
    a,b,c = triangles.T
    cross = np.cross(positions[b]-positions[a], positions[c]-positions[a])
    length = np.linalg.norm(cross, axis=1)
    # Normals are signed bytes. Leave grazing or mixed evidence alone.
    reverse = length > 1e-10
    for corner in (a,b,c):
        reverse &= np.einsum('ij,ij->i', cross, normals[corner]) < -64*length
    result = triangles.copy()
    result[reverse] = triangles[reverse, ::-1]
    return result.reshape(indices.shape)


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


def carriage_finish(parts):
    """Bake short-range occlusion between fixed parts on one moving car."""
    points = np.vstack([p for p, _, _, _, _ in parts])
    cell = .024
    origin = points.min(axis=0) - .24
    size = np.ceil((points.max(axis=0)-origin+.24)/cell).astype(int)
    occupied = np.zeros(size, dtype=bool)
    for p, _, _, idx, _ in parts:
        # Sample triangle interiors too: flat panels have very few vertices.
        a,b,c = p[idx.reshape(-1,3)].transpose(1,0,2)
        span = np.maximum.reduce([np.linalg.norm(v, axis=1) for v in (a-b,b-c,c-a)])
        steps = np.ceil(span/cell).clip(1,128).astype(int)
        for n in np.unique(steps):
            select = steps == n
            i,j = np.tril_indices(n+1)
            v = a[select,None] + (b-a)[select,None]*(j/n)[:,None] + (c-a)[select,None]*((i-j)/n)[:,None]
            occupied[tuple(((v.reshape(-1,3)-origin)/cell).astype(int).T)] = True
    normals = np.vstack([n for _, n, _, _, _ in parts]).astype('f4')/127
    total = np.zeros(len(points))
    shade = np.zeros(len(points))
    probes = (points-origin)/cell + normals*.8
    for direction in np.ndindex(3,3,3):
        d = np.array(direction)-1.
        if not d.any():
            continue
        d /= np.linalg.norm(d)
        weight = np.maximum((normals*d).sum(axis=1), 0)
        cover = np.zeros(len(points))
        for distance in (1.2, 2.3, 3.6, 5., 7.):
            hit = occupied[tuple((probes+d*distance).astype(int).T)]
            cover = np.maximum(cover, hit*(1.-distance/10.))
        shade += weight*cover
        total += weight
    gain = 1.-.7*shade/np.maximum(total,1.e-5)
    offset = 0
    for p, _, rgba, _, key in parts:
        result = rgba.copy()
        # Indicator lenses use emissive artwork. Do not bake shadows on them.
        if not key >> 16:
            light = gain[offset:offset+len(p),None]
            result[:,:3] = np.rint(rgba[:,:3]*light).astype('u1')
        offset += len(p)
        yield result


def shade_carriages(groups):
    for car in range(1,7):
        refs = [(batch,i,key) for (part,_,key,_),batch in groups.items()
                if part == car for i in range(len(batch))]
        if not refs:
            continue
        parts = []
        for batch,i,key in refs:
            p,n,_,color,idx = batch[i]
            parts.append((np.frombuffer(p,'<f4').reshape(-1,3),
                          np.frombuffer(n,'i1').reshape(-1,3),
                          np.frombuffer(color,'u1').reshape(-1,4),idx,key))
        for (batch,i,_), result in zip(refs,carriage_finish(parts)):
            p,n,uv,_,idx = batch[i]
            batch[i] = p,n,uv,result.tobytes(),idx


def bake(folder, suffix, catalog=None):
    groups = defaultdict(list)
    with (folder/f'scene{suffix}.raw').open('rb') as src, (folder/f'park{suffix}.bin').open('wb') as dest:
        dest.write(b'CV04' if catalog is not None and suffix != 1 else b'CV03')
        mapped = [False]
        cards = set()
        hedge = {}
        pines = set()
        broadleaf = None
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
                if path.startswith('res://assets/foliage/pinecard_paint'):
                    pines.add(len(mapped))
                if path.startswith('res://assets/foliage/leafcard_paint'):
                    broadleaf = len(mapped)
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
        if suffix == "" and broadleaf is not None:
            for p,n,uv,c,idx in chain(perimeter_shrubs(), verge_understory()):
                tile = tuple(np.floor(p.mean(0)[[0,2]]/16))
                key = (0, broadleaf, (1<<11) | (22<<1) | 1, tile)
                groups[key].append((p.tobytes(),(n*127).round().astype('i1').tobytes(),
                                    uv.tobytes(),c.tobytes(),idx))
        if suffix in ("", 6):
            shade_carriages(groups)
        # Append generated atlases after the source textures to retain IDs.
        palms = {}
        for _,tex,surface,_ in groups:
            if surface & 4096 and tex not in palms:
                palms[tex] = len(mapped)
                cards.add(len(mapped))
                mapped.append(False)
                material(dest, palm_frond(hedge[tex]), True, None, None, catalog, suffix == 1)
        glass = None
        # city.inc glass: roughness 7/31 and metallic 9/31.
        pane = (0, 0, 7 << 1 | 9 << 6)
        if suffix == '' and any(key[:3] == pane for key in groups):
            glass = len(mapped)
            mapped.append(False)
            material(dest, window_atlas(), False, None, None, albedo=True)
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
            packed = [stream[keep] for stream in streams]
            if (part, tex, surface) == pane:
                packed[3] = city_glass(packed[0].view('<f4'), packed[3])
                if glass is not None and len(keep) % 24 == 0:
                    tex = glass
                    packed[2] = window_uv(packed[0].view('<f4'), packed[1].view('i1'))
                    packed[3] = pane_transmission(packed[3])
            if suffix == '' and part == 0 and surface == (24 << 1 | 9 << 6):
                packed, triangles = bench_supports(packed, triangles)
            if tex == broadleaf:
                packed, triangles = crown_tips(packed, triangles)
            if tex in palms.values():
                packed = drape_palms(packed, triangles)
            if tex in pines:
                packed, triangles = pine_sprays(packed, triangles)
                packed = twist_pines(packed, triangles)
            if not surface & (1 | 1 << 11):
                triangles = align_solid_faces(packed[0].view('<f4'), packed[1].view('i1'), triangles)
            dest.write(pack('<6I',2,part,tex,surface,len(packed[0]),triangles.size))
            for stream in packed:
                dest.write(stream.tobytes())
            if mapped[tex]:
                positions = packed[0].view('<f4')
                normals = packed[1].view('i1').astype('f4')
                uv = packed[2].view('<f4')
                dest.write(tangents(positions,uv,normals,triangles))
            dest.write(triangles.tobytes())
        dest.write(bytes(4))
    print(len(groups), 'mesh batches,',sum(mapped),'normal maps,',softened,'smoothed vertices,',len(cards),'leaf atlases')


if __name__ == '__main__':
    catalog = []
    for suffix in ['', 1, 2, 3, 4, 5, 6, 7]:
        bake(Path(sys.argv[1]), suffix, catalog if suffix in range(1, 6) else None)
