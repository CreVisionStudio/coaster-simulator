import unittest
from io import BytesIO
import numpy as np
from PIL import Image
from surfaces import palm_frond, detail, tangents, curve_normals, mip_chain


class SurfaceTest(unittest.TestCase):
    def test_mirrored_and_collapsed_uvs(self):
        xyz = np.array([[0,0,0],[1,0,0],[0,1,0]], dtype='f4')
        normals = np.tile([0,0,1], (3,1)).astype('f4')
        for scale in (1, -1, 0):
            uv = xyz[:, :2].copy()
            uv[:, 0] *= scale
            result = tangents(xyz, uv, normals, np.arange(3))
            t = np.frombuffer(result, 'i1').reshape(-1,4) / 127.
            np.testing.assert_allclose(np.linalg.norm(t[:,:3], axis=1), 1.)
            np.testing.assert_allclose(t[:,2], 0.)
            if scale:
                np.testing.assert_allclose(t[:,0], scale)
                np.testing.assert_allclose(t[:,3], scale)

    def test_smooth_only_shallow_creases(self):
        p = np.zeros((6,3),dtype='f4')
        p[:,0] = [0,0,1,1,2,2]
        normals = np.array([[120,41,0],[120,-41,0],[127,0,0],[0,127,0],
                            [0,0,-127],[0,0,127]],dtype='i1')
        result = curve_normals(p, normals)
        np.testing.assert_array_equal(result[:2], [[127,0,0],[127,0,0]])
        np.testing.assert_array_equal(result[2:], normals[2:])

    def test_leaf_cutout_keeps_base_level(self):
        image = Image.new('RGBA',(16,16))
        image.putalpha(Image.fromarray(np.tile(np.arange(16,dtype='u1')*17,(16,1))))
        buf = BytesIO()
        mip_chain(buf, image, True)
        self.assertEqual(buf.getvalue()[12:12+1024],image.tobytes())

    def test_palm_has_continuous_rib_and_individual_leaflets(self):
        card = palm_frond(Image.new('RGBA',(8,8),'green'),256)
        visible = np.asarray(card)[:,:,3] >= 108
        self.assertTrue(visible[128].all())
        self.assertFalse(visible[0].any())
        self.assertGreater(np.count_nonzero(np.diff(visible[155])),24)

    def test_linear_maps_are_optional(self):
        img = Image.new('RGBA', (4,2))
        for flags in range(4):
            buf = BytesIO()
            detail(buf, img if flags & 1 else None, img if flags & 2 else None)
            self.assertEqual(buf.getvalue()[0], flags)
            self.assertEqual(buf.tell(), 4 + flags.bit_count() * (12 + (8+2+1)*4))


if __name__ == '__main__':
    unittest.main()
