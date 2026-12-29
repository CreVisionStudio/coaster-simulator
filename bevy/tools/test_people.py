"""Validate the topology and skinning of every refined guest and operator."""
import unittest
import numpy as np
from people import ROOT, Glb, refine_skin


class People(unittest.TestCase):
    def test_all_rigs(self):
        models = sorted(ROOT.glob('*_Adult_*.glb')) + sorted(ROOT.glob('Security_*_01.glb'))
        self.assertEqual(len(models), 30)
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
                        data, result = refine_skin(old, tri, part == 'head')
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


if __name__ == '__main__':
    unittest.main()
