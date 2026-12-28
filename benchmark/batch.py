"""Join static surfaces sharing a material. Keep one identical asset for both engines."""
import argparse
from collections import defaultdict
from pathlib import Path
import shutil
import struct

import numpy as np


def batch(source, dest):
    if source.resolve() == dest.resolve():
        raise ValueError("use a separate output")
    groups = defaultdict(list)
    triangles = 0
    with source.open("rb") as src, dest.open("wb") as out:
        header = src.read(52)
        assert header[:4] == b"PRK1"
        out.write(header)
        while True:
            tag, = struct.unpack("<I", src.read(4))
            if tag == 0:
                break
            if tag == 1:
                w, h = struct.unpack("<II", src.read(8))
                out.write(struct.pack("<III", 1, w, h))
                out.write(src.read(w*h*4))
                continue
            assert tag == 2
            texture, mask, n, k = struct.unpack("<4I", src.read(16))
            attrs = [src.read(n*size) for size in (12, 8, 16)]
            ids = np.frombuffer(src.read(k*4), dtype="<u4")
            assert k % 3 == 0 and ids.max() < n
            groups[texture, mask].append((n, attrs, ids))
            triangles += k//3
        assert not src.read(1)
        for (texture, mask), meshes in groups.items():
            n = sum(m[0] for m in meshes)
            k = sum(len(m[2]) for m in meshes)
            out.write(struct.pack("<5I", 2, texture, mask, n, k))
            for stream in range(3):
                for _, attrs, _ in meshes:
                    out.write(attrs[stream])
            base = 0
            for size, _, ids in meshes:
                out.write((ids + np.uint32(base)).astype("<u4").tobytes())
                base += size
        out.write(bytes(4))
    shutil.copyfile(str(source)+".tsv", str(dest)+".tsv")
    print(f"{len(groups)} batches, {triangles} triangles")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("source", type=Path)
    parser.add_argument("dest", type=Path)
    args = parser.parse_args()
    batch(args.source, args.dest)
