"""Validate the topology and skinning of every refined guest and operator."""
import unittest
from heads import CAST, anatomy, haircut
import numpy as np
from people import ROOT, Glb, tailor
from fibers import WARDROBE, weave


class People(unittest.TestCase):
    def test_all_rigs(self):
        models = sorted(ROOT.glob('*_Adult_*.glb')) + sorted(ROOT.glob('Security_*_01.glb'))
        self.assertEqual(len(models), 30)
        seen = set()
        for path in models:
            with self.subTest(model=path.name):
                src = Glb(path)
                gained = 0
                for mesh in src.doc['meshes']:
                    for p in mesh['primitives']:
                        part = src.doc['materials'][p['material']]['name'].split('_')[-1]
                        if part != 'body':
                            continue
                        old = [src.array(p['attributes'][k]) for k in
                               ('POSITION', 'NORMAL', 'TEXCOORD_0', 'JOINTS_0', 'WEIGHTS_0')]
                        tri = src.array(p['indices']).ravel()
                        name = src.doc['materials'][p['material']]['name'].split('_')[0]
                        seen.add(name)
                        coverage = weave(name,old,tri,(128,128)).mean()
                        self.assertTrue(.01 < coverage < .85)
                        data, result = tailor(name,old,tri)
                        for before, after in zip(old, data):
                            np.testing.assert_array_equal(before, after[:len(before)])
                            self.assertTrue(np.isfinite(after).all())
                        self.assertLess(result.max(), len(data[0]))
                        self.assertLess(data[3].max(), len(src.doc['skins'][0]['joints']))
                        np.testing.assert_allclose(data[4].sum(axis=1), 1, atol=.002)
                        added = len(data[0]) - len(old[0])
                        self.assertEqual(len(result) - len(tri), 6 * added)
                        gained += added
                self.assertGreater(gained, 0)
        self.assertEqual(seen, set(CAST))
        self.assertEqual(seen, set(WARDROBE))

    def test_distinct_surfaces(self):
        shapes = set()
        for name,c in CAST.items():
            for build in (anatomy, haircut):
                arrays, idx = build(c,name.startswith('m'),[13,12,11])
                p,n,uv,b,w = arrays
                self.assertTrue(all(np.isfinite(a).all() for a in arrays))
                self.assertLess(idx.max(),len(p))
                self.assertEqual(len(idx)%3,0)
                self.assertTrue(((uv>=0)&(uv<=1)).all())
                np.testing.assert_allclose(w.sum(axis=1),1,atol=1e-5)
                np.testing.assert_allclose(np.linalg.norm(n,axis=1),1,atol=.001)
                if build is anatomy:
                    shapes.add(p.tobytes())
        self.assertEqual(len(shapes),30)


if __name__ == '__main__':
    unittest.main()
