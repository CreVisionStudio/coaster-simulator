"""Pack the supplied Rocketbox GLBs for Bevy skinning. No runtime GLTF importer."""
from pathlib import Path
from io import BytesIO
import json
import struct
import numpy as np
from PIL import Image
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


def model(path,sex,names,index):
    src=Glb(path)
    d=src.doc
    skin,=d['skins']
    primitives=[p for mesh in d['meshes'] for p in mesh['primitives']]
    with (OUT/f'{index}.skin').open('wb') as f:
        f.write(b"SK02")
        uint(f,sex,len(skin['joints']),len(primitives))
        for joint in skin['joints']:
            uint(f,names[d['nodes'][joint]['name']])
        f.write(src.array(skin['inverseBindMatrices']).astype('<f4').tobytes())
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
            normal = texture(material.get('normalTexture'), 256)
            orm = texture(pbr.get('metallicRoughnessTexture'), 256)
            if orm is not None:
                # glTF's R channel is unused without a matching occlusion map.
                orm.putalpha(255)
                orm = Image.merge('RGBA',(orm.getchannel('A'),*orm.split()[1:]))
            indices=src.array(p['indices']).astype('<u4')
            uint(f,len(src.array(attrs['POSITION'])),len(indices),int(material.get('alphaMode','OPAQUE')!='OPAQUE'))
            mip_chain(f,texture(pbr['baseColorTexture'],512))
            detail(f,normal,orm)
            if normal is not None:
                f.write(tangents(src.array(attrs['POSITION']),src.array(attrs['TEXCOORD_0']),
                                 src.array(attrs['NORMAL']),indices))
            for attr in ['POSITION','NORMAL','TEXCOORD_0','JOINTS_0','WEIGHTS_0']:
                data=src.array(attrs[attr])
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
