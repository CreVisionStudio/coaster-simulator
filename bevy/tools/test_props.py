"""Check every prop's normal and paintable variants in the real release asset."""
import re
from pathlib import Path
from struct import unpack
import unittest
import numpy as np


class PropCatalog(unittest.TestCase):
    def test_each_prop_has_one_recipe(self):
        source = Path('../main.gd').read_text()
        defs = source.split('func _decor_defs()',1)[1].split('func _decor_def(',1)[0]
        ids = re.findall(r'"id": "([^"]+)"', defs)
        recipes = re.findall(r'^\t\t"([^"]+)":',Path('tools/props.inc').read_text(),re.M)
        self.assertEqual(len(ids),58)
        self.assertCountEqual(recipes,ids)

    def test_packed_meshes(self):
        totals = np.zeros(58*3+12, dtype=int)
        with Path('data/park7.bin').open('rb') as file:
            def ints(n):
                return unpack('<'+'I'*n,file.read(4*n))

            def skip_image():
                w,h,levels = ints(3)
                file.seek(sum(max(1,w>>m)*max(1,h>>m)*4 for m in range(levels)),1)

            self.assertEqual(file.read(4),b'CV03')
            mapped = [False]
            while True:
                tag, = ints(1)
                if tag == 0:
                    break
                if tag == 1:
                    skip_image()
                    flags, = ints(1)
                    mapped.append(bool(flags&1))
                    for _ in range(flags.bit_count()):
                        skip_image()
                    continue
                self.assertEqual(tag,2)
                slot,tex,_,n,k = ints(5)
                points = np.frombuffer(file.read(n*12),'<f4')
                self.assertTrue(np.isfinite(points).all(),slot)
                file.seek(n*(15+4*mapped[tex]),1)
                indices = np.frombuffer(file.read(k*4),'<u4')
                self.assertEqual(k%3,0)
                self.assertLess(int(indices.max()),n)
                totals[slot] += k//3
            self.assertFalse(file.read(1))
        for i in range(58):
            regular,fixed,tinted = totals[i*3:i*3+3]
            self.assertGreater(regular,0,i)
            self.assertGreater(fixed+tinted,0,i)
            self.assertGreater(tinted,0,i)
        self.assertTrue(np.all(totals[174:]>0),totals[174:])


if __name__ == '__main__':
    unittest.main()
