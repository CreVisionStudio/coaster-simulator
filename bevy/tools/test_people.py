"""Validate the topology and skinning of every refined guest and operator."""
import unittest
from faces import PROFILES, rebuild, surface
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
                        if part not in ('head', 'body'):
                            continue
                        old = [src.array(p['attributes'][k]) for k in
                               ('POSITION', 'NORMAL', 'TEXCOORD_0', 'JOINTS_0', 'WEIGHTS_0')]
                        tri = src.array(p['indices']).ravel()
                        if part == 'head':
                            name = src.doc['materials'][p['material']]['name'].split('_')[0]
                            seen.add(name)
                            data, result = rebuild(name, old, tri)
                            self.assertGreater(len(data[0]) - len(old[0]), 100)
                            self.assertGreater(np.count_nonzero(np.linalg.norm(
                                data[0][:len(old[0])] - old[0],axis=1) > .001), 40)
                        else:
                            name = src.doc['materials'][p['material']]['name'].split('_')[0]
                            coverage = weave(name,old,tri,(128,128)).mean()
                            self.assertTrue(.01 < coverage < .85)
                            data, result = tailor(name,old,tri)
                        for before, after in zip(old, data):
                            if part != 'head' or before is not old[0] and before is not old[1]:
                                np.testing.assert_array_equal(before, after[:len(before)])
                            self.assertTrue(np.isfinite(after).all())
                        self.assertLess(result.max(), len(data[0]))
                        self.assertLess(data[3].max(), len(src.doc['skins'][0]['joints']))
                        np.testing.assert_allclose(data[4].sum(axis=1), 1, atol=.002)
                        added = len(data[0]) - len(old[0])
                        self.assertEqual(len(result) - len(tri), 6 * added)
                        gained += added
                self.assertGreater(gained, 0)
        self.assertEqual(seen, set(PROFILES))
        self.assertEqual(seen, set(WARDROBE))

    def test_distinct_surfaces(self):
        uv = np.array([[128,88],[135,91],[145,82],[136,118],[132,100]])/256
        self.assertEqual(len({surface(k, uv).round(5).tobytes() for k in PROFILES}),30)


if __name__ == '__main__':
    unittest.main()
