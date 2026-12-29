"""Pack the supplied Rocketbox GLBs for Bevy skinning. No runtime GLTF importer."""
from pathlib import Path
from io import BytesIO
import json
import struct
import numpy as np
from PIL import Image
from heads import generate
from fibers import textile, garment, FINISH, WARDROBE
from surfaces import detail, mip_chain, tangents

ROOT = Path('../assets/rocketbox')
OUT = Path('data/people')
OUT.mkdir(exist_ok=True,parents=True)


class Glb:
    def __init__(self, path):
        with path.open('rb') as f:
            assert f.read(4)==b'glTF'
            f.seek(12)
            n,kind=struct.unpack('<II',f.read(8))
            assert kind==0x4e4f534a
            self.doc=json.loads(f.read(n))
            f.read(8)
            self.data=f.read()

    def view(self,i):
        v=self.doc['bufferViews'][i]
        start=v.get('byteOffset',0)
        assert 'byteStride' not in v
        return self.data[start:start+v['byteLength']]

    def array(self,i):
        a=self.doc['accessors'][i]
        dtype={5121:'u1',5123:'<u2',5125:'<u4',5126:'<f4'}[a['componentType']]
        return np.frombuffer(self.view(a['bufferView']),dtype,offset=a.get('byteOffset',0)).reshape(a['count'],-1)


def uint(f,*values):
    f.write(struct.pack('<%dI'%len(values),*values))


def clips(sex):
    src=Glb(ROOT/('anim_'+sex+'.glb'))
    nodes=src.doc['nodes']
    names={node['name']:i for i,node in enumerate(nodes)}
    animations={a['name']:a for a in src.doc['animations']}
    with (OUT/(sex+'.pose')).open('wb') as f:
        uint(f,len(nodes))
        for node in nodes:
            parent=next((j for j,n in enumerate(nodes) if names[node['name']] in n.get('children',[])),len(nodes))
            assert parent>names[node['name']]
            uint(f,parent)
        for name in ['idle','walk','sit_chair_idle','wave','talk']:
            a=animations[name]
            n=round(24*max(src.array(ch['input'])[-1,0] for ch in a['samplers']))
            frames=np.empty((n,len(nodes),7),'<f4')
            for j,node in enumerate(nodes):
                frames[:,j,:3]=node.get('translation',[0,0,0])
                frames[:,j,3:]=node.get('rotation',[0,0,0,1])
            for ch in a['channels']:
                sample=a['samplers'][ch['sampler']]
                times=src.array(sample['input']).ravel()
                keys=src.array(sample['output'])
                idx=np.searchsorted(times,np.arange(n)/24.+1e-6,side='right').clip(1)-1
                rot=ch['target']['path']=='rotation'
                values=frames[:,ch['target']['node'],3:] if rot else frames[:,ch['target']['node'],:3]
                values[:]=keys[idx]
                if sample.get('interpolation','LINEAR')=='LINEAR' and len(times)>1:
                    end=np.minimum(idx+1,len(times)-1)
                    t=((np.arange(n)/24.-times[idx])/np.maximum(1e-6,times[end]-times[idx])).clip(0,1)[:,None]
                    b=keys[end].copy()
                    if rot:
                        b[(b*values).sum(axis=1)<0]*=-1
                    values[:]+=t*(b-values)
            # Game routes supply translation. Keep the vertical motion of each stride.
            if name=="walk":
                frames[:,names["Bip01 Pelvis"],2]=0.
            q=frames[:,:,3:]
            q/=np.linalg.norm(q,axis=2,keepdims=True)
            assert np.isfinite(frames).all()
            uint(f,n)
            f.write(frames.tobytes())
    return names


def refine_skin(data, indices, garment_name=None):
    """Split mutually longest interior edges with a bounded Hermite midpoint.

    Keep UV island borders intact, including seams between separate primitives.
    Only split pairs whose combined skin weights fit the four-influence rig.
    """
    pos, normal, uv, joints, weights = data
    tri = indices.reshape(-1, 3)
    edge = np.roll(tri, -1, axis=1)
    length = np.linalg.norm(pos[edge] - pos[tri], axis=2)
    corner = length.argmax(axis=1)
    ordered = np.take_along_axis(tri, (corner[:, None] + np.arange(3)) % 3, axis=1)
    base = np.int64(len(pos))
    key = np.minimum(tri, edge).astype('i8') * base + np.maximum(tri, edge)
    ids, counts = np.unique(key, return_counts=True)
    chosen = key[np.arange(len(tri)), corner]
    unique, n = np.unique(chosen, return_counts=True)
    pairs = unique[(n == 2) & (counts[np.searchsorted(ids, unique)] == 2)]
    a, b = divmod(pairs, base)
    delta = pos[b] - pos[a]
    bend = (delta * (normal[b] - normal[a])).sum(axis=1) / 8
    smooth = ((normal[a] * normal[b]).sum(axis=1) > 0.55)
    good = smooth & (np.abs(bend) > 0.00055)
    if garment_name:
        good &= garment(garment_name,(pos[a]+pos[b])/2)
    pairs, a, b, bend = (x[good] for x in (pairs, a, b, bend))
    influence = np.zeros((len(a), int(joints.max()) + 1), dtype='f4')
    for endpoints in (a, b):
        np.add.at(influence, (np.arange(len(a))[:, None], joints[endpoints]), weights[endpoints] / 2)
    keep = (influence > 0).sum(axis=1) <= 4
    pairs, a, b, bend, influence = (x[keep] for x in (pairs, a, b, bend, influence))
    if not len(a):
        return data, indices
    mid_j = np.argsort(-influence, axis=1)[:, :4]
    mid_j = np.pad(mid_j, ((0, 0), (0, 4 - mid_j.shape[1])))
    mid_w = np.take_along_axis(influence, mid_j, axis=1)
    mid_w[:, min(4, influence.shape[1]):] = 0
    mid_n = normal[a] + normal[b]
    mid_n /= np.linalg.norm(mid_n, axis=1, keepdims=True)
    limit = FINISH[WARDROBE[garment_name][0]][2] if garment_name else 0.003
    mid_p = (pos[a] + pos[b]) / 2 + mid_n * bend.clip(-limit, limit)[:, None]
    new = [mid_p, mid_n, (uv[a] + uv[b]) / 2, mid_j, mid_w]
    split = np.isin(chosen, pairs)
    i, j, k = ordered[split].T
    m = base + np.searchsorted(pairs, chosen[split])
    result = np.vstack((tri[~split], np.column_stack((i, m, k)), np.column_stack((m, j, k))))
    assert len(result) == len(tri) + 2 * len(a)
    return [np.vstack((old, extra)) for old, extra in zip(data, new)], result.astype('<u4').ravel()


def tailor(name, arrays, indices):
    arrays, indices = refine_skin(arrays, indices)
    return refine_skin(arrays, indices, name)


def model(path,sex,names,index):
    src=Glb(path)
    d=src.doc
    skin,=d['skins']
    primitives=[p for mesh in d['meshes'] for p in mesh['primitives']]
    primitives = [p for p in primitives if not d['materials'][p['material']]['name'].endswith(('_head','_opacity'))]
    body, = [d['materials'][p['material']]['name'] for p in primitives
             if d['materials'][p['material']]['name'].endswith('_body')]
    bones = [d['nodes'][j]['name'] for j in skin['joints']]
    binding = [bones.index('Bip01 '+k) for k in ('Head','Neck','Spine2')]
    heads = list(generate(body.split('_')[0],binding))
    with (OUT/f'{index}.skin').open('wb') as f:
        f.write(b"SK02")
        uint(f,sex,len(skin['joints']),len(primitives)+len(heads))
        for joint in skin['joints']:
            uint(f,names[d['nodes'][joint]['name']])
        f.write(src.array(skin['inverseBindMatrices']).astype('<f4').tobytes())
        channels = ['POSITION','NORMAL','TEXCOORD_0','JOINTS_0','WEIGHTS_0']
        for arrays, indices, color, orm, normal in heads:
            coverage = color.getextrema()[3][0] < 255
            uint(f,len(arrays[0]),len(indices),int(coverage))
            mip_chain(f,color,coverage)
            detail(f,normal,orm)
            if normal is not None:
                f.write(tangents(arrays[0], arrays[2], arrays[1], indices))
            for attr,data in zip(channels,arrays):
                f.write(data.astype('<u2' if attr=='JOINTS_0' else '<f4').tobytes())
            f.write(indices.tobytes())
        for p in primitives:
            attrs=p['attributes']
            material=d['materials'][p['material']]
            def texture(slot, limit):
                if slot is None:
                    return None
                ref = d['textures'][slot['index']]
                img = d['images'][ref['source'] if 'source' in ref else ref['extensions']['EXT_texture_webp']['source']]
                image = Image.open(BytesIO(src.view(img['bufferView']))).convert('RGBA')
                image.thumbnail((limit,limit))
                return image
            pbr = material['pbrMetallicRoughness']
            part = material['name'].split('_')[-1]
            color = texture(pbr['baseColorTexture'],512)
            normal = texture(material.get('normalTexture'), 512 if part in ('head','body') else 256)
            orm = texture(pbr.get('metallicRoughnessTexture'), 256)
            if orm is not None:
                # glTF's R channel is unused without a matching occlusion map.
                orm.putalpha(255)
                orm = Image.merge('RGBA',(orm.getchannel('A'),*orm.split()[1:]))
            indices=src.array(p['indices']).astype('<u4')
            arrays = [src.array(attrs[attr]) for attr in channels]
            if part == 'body':
                if normal and orm:
                    normal,orm = textile(color,normal,orm,part,(body.split('_')[0],arrays,indices))
                arrays, indices = tailor(material['name'].split('_')[0], arrays, indices)
            uint(f,len(arrays[0]),len(indices),int(material.get('alphaMode','OPAQUE')!='OPAQUE'))
            mip_chain(f,color,part == 'opacity')
            detail(f,normal,orm)
            if normal is not None:
                f.write(tangents(arrays[0], arrays[2], arrays[1], indices))
            for attr, data in zip(channels, arrays):
                if attr=='JOINTS_0':
                    assert data.max()<len(skin['joints'])
                if attr=='WEIGHTS_0':
                    assert np.allclose(data.sum(axis=1),1,atol=.002)
                f.write(data.astype('<u2' if attr=='JOINTS_0' else '<f4').tobytes())
            f.write(indices.tobytes())


if __name__=='__main__':
    count=0
    for sex,label in enumerate(['Female','Male']):
        names=clips(label.lower())
        for path in sorted(ROOT.glob(label+'_Adult_*.glb')):
            model(path,sex,names,count)
            count+=1
        model(ROOT/('Security_'+label+'_01.glb'),sex,names,28+sex)
    assert count==28
    print('Packed',count,'guests and 2 staff rigs')
