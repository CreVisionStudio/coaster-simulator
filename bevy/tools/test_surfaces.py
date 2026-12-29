import unittest
from io import BytesIO
import numpy as np
from PIL import Image
from surfaces import detail, tangents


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

    def test_linear_maps_are_optional(self):
        img = Image.new('RGBA', (4,2))
        for flags in range(4):
            buf = BytesIO()
            detail(buf, img if flags & 1 else None, img if flags & 2 else None)
            self.assertEqual(buf.getvalue()[0], flags)
            self.assertEqual(buf.tell(), 4 + flags.bit_count() * (12 + (8+2+1)*4))


if __name__ == '__main__':
    unittest.main()
