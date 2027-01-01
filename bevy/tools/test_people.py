"""Validate the topology and skinning of every refined guest and operator."""
import unittest
from heads import POSES, landmarks, lids, CAST, anatomy, haircut, roots, scalp, strands
import numpy as np
from people import ROOT, Glb, tailor
from fibers import WARDROBE, weave


class People(unittest.TestCase):
    def test_neck_seam_and_anatomy(self):
        from heads import neck_surface
        u, t = np.meshgrid(np.linspace(0,1,49),np.linspace(0,1,21))
        for male in (False,True):
            x,y,z = neck_surface(u,t,male)
            xyz = np.stack([x,y,z],axis=-1)
            np.testing.assert_allclose(xyz[:,0],xyz[:,-1],atol=1e-9)
            np.testing.assert_allclose(x,-x[:,::-1],atol=1e-9)
            np.testing.assert_allclose(z,z[:,::-1],atol=1e-9)
            self.assertTrue((np.diff(y,axis=0)>0).all())
            self.assertGreater(z[10,24], z[10,0])
            self.assertGreater(x[0].max(), x[10].max())

    def test_atlas_separates_ear_neck_and_face(self):
        from heads import face_uv, neck_uv, angles, atlas_angles
        u = np.linspace(0, 1, 81)
        np.testing.assert_allclose(atlas_angles(face_uv(u)), angles(u), atol=1e-9)
        np.testing.assert_allclose(face_uv(u[u >= .2]), u[u >= .2])
        x, y = neck_uv(u, u)
        self.assertGreater(face_uv(0) - max(x.max(), .061 + .037), 8/512)
        self.assertGreater(y.min() - (.47 + 30*.0033), 8/512)

    def test_lip_color_stops_at_corners(self):
        from heads import lip_mask
        for c in CAST.values():
            x = np.array([0., c.mouth, -c.mouth, c.mouth + 15])
            lip = np.clip(1 - (x/c.mouth)**2, 0, 1)
            mask = lip_mask(np.zeros_like(x), 4., lip, 0.)
            np.testing.assert_array_equal(mask, [1., 0., 0., 0.])

    def test_indirect_light_under_the_lid(self):
        from heads import face_occlusion
        for c in CAST.values():
            _, upper, lower = lids(c, 0.)
            levels = np.array([upper-.5, lower+.5, -42.])
            ao = face_occlusion(0., 0., levels, upper, np.array([1.,1.,0.]), 0.)
            self.assertTrue(.3 <= ao[0] < ao[1] < ao[2] <= 1.)
            self.assertAlmostEqual(ao[2], 1.)
            self.assertEqual(face_occlusion(np.pi, 0., 0., upper, 1., 0.), 1.)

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

    def test_hairline_coverage(self):
        a = np.linspace(-np.pi,np.pi,401)
        for i,c in enumerate(CAST.values()):
            line = roots(c,a)
            self.assertTrue(np.isfinite(line).all())
            self.assertAlmostEqual(line[0],line[-1],places=5)
            self.assertTrue((scalp(c,a,line-16,0)==0).all())
            self.assertTrue((scalp(c,a,line+10,0)[abs(a)>1.65]==0).all())
            color,normal = strands(c,i)
            for texture in (color, normal):
                pixels = np.asarray(texture)
                np.testing.assert_array_equal(pixels[:,0], pixels[:,-1])
            alpha = np.asarray(color)[:,:,3]
            self.assertTrue((alpha[:200]==255).all())
            self.assertTrue(np.any((alpha>0)&(alpha<255)))
            self.assertLess(alpha[-1].mean(),30)

    def test_face_detail_alignment(self):
        from heads import complexion, relief
        c = next(iter(CAST.values()))
        color, orm = complexion(c, 0)
        normal = relief(c)
        self.assertEqual(color.size, orm.size)
        self.assertEqual(color.size, normal.size)
        field = np.asarray(normal.convert("RGB"), dtype=float)/127.5 - 1
        np.testing.assert_allclose(np.linalg.norm(field,axis=-1), 1, atol=.014)
        self.assertTrue((field[...,2] > 0).all())

    def test_smile_arc_preserves_each_corner(self):
        from heads import smile_arc
        for name, c in CAST.items():
            lift, bias = POSES[name][:2]
            x = np.array([-2., -1., 0., 1., 2.])*c.mouth
            np.testing.assert_allclose(smile_arc(x, c.mouth, lift, bias),
                                       [lift-bias, lift-bias, 0, lift+bias, lift+bias])

    def test_expression_charts(self):
        self.assertEqual(set(CAST),set(POSES))
        self.assertEqual(len(set(POSES.values())),30)
        for name,c in CAST.items():
            lift,bias,gap,_,_,dx,dy = POSES[name]
            # A raised corner meets the seam on both sides. The pupils
            # stay within the opening at the selected gaze.
            sides = np.array([-1.,1.])
            _,_,_,m,_,_ = landmarks(c,sides*c.mouth,-63+lift+sides*bias)
            np.testing.assert_allclose(m,0,atol=.001)
            _,upper,lower = lids(c,dx*sides-.55)
            self.assertTrue(((lower<.78+dy)&(.78+dy<upper)).all())
            self.assertLessEqual(gap,4)

    def test_profile_preserves_landmarks_and_never_overshoots(self):
        from heads import profile
        levels = [-20, -4, 1, 4, 15, 16]
        values = [10, 15, 15, 12, 3, 8]
        np.testing.assert_allclose(profile(levels, levels, values), values)
        for i, (a, b) in enumerate(zip(values, values[1:])):
            y = np.linspace(levels[i], levels[i+1], 200)
            samples = profile(y, levels, values)
            self.assertGreaterEqual(samples.min(), min(a,b))
            self.assertLessEqual(samples.max(), max(a,b))
            self.assertTrue(np.all(np.diff(samples)*np.sign(b-a) >= 0))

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
