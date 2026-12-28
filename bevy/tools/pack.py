"""Batch rigid geometry by part and material. Build mip levels once, offline."""
from collections import defaultdict
from pathlib import Path
from struct import pack, unpack
import sys
import numpy as np
from PIL import Image


def bake(folder):
    groups = defaultdict(list)
    with (folder/'scene.raw').open('rb') as src, (folder/'park.bin').open('wb') as dest:
        dest.write(b'CV01')
        while True:
            tag, = unpack('<I', src.read(4))
            if tag == 0:
                break
            if tag == 1:
                w,h = unpack('<II',src.read(8))
                img = Image.frombytes('RGBA',(w,h),src.read(w*h*4))
                dest.write(pack('<4I',1,w,h,max(w,h).bit_length()))
                while True:
                    dest.write(img.tobytes())
                    if img.size == (1,1):
                        break
                    img = img.resize((max(1,img.width//2),max(1,img.height//2)),Image.Resampling.LANCZOS)
                continue
            assert tag == 2
            part,tex,mask,n,k = unpack('<5I',src.read(20))
            pos = np.frombuffer(src.read(n*12),'<f4').reshape(-1,3)
            norm = np.frombuffer(src.read(n*12),'<f4').reshape(-1,3)
            uv = src.read(n*8)
            color = np.frombuffer(src.read(n*16),'<f4').reshape(-1,4)
            idx = np.frombuffer(src.read(k*4),'<u4').reshape(-1,3)
            # Godot and Bevy use opposite front-face winding.
            tile = (0,0) if part else tuple(np.floor(pos.mean(0)[[0,2]]/16))
            groups[part,tex,mask,tile].append((pos.tobytes(),(norm*127).round().astype('i1').tobytes(),
                uv, (color.clip(0,1)*255).round().astype('u1').tobytes(),idx[:,::-1]))
        for (part,tex,mask,_),meshes in groups.items():
            n = sum(len(m[0])//12 for m in meshes)
            k = sum(m[4].size for m in meshes)
            dest.write(pack('<6I',2,part,tex,mask,n,k))
            for stream in range(4):
                for mesh in meshes:
                    dest.write(mesh[stream])
            base = 0
            for mesh in meshes:
                dest.write((mesh[4]+np.uint32(base)).astype('<u4').tobytes())
                base += len(mesh[0])//12
        dest.write(bytes(4))
    print(len(groups), 'mesh batches')


if __name__ == '__main__':
    bake(Path(sys.argv[1]))
