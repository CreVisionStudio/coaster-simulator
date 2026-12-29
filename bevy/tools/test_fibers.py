import unittest
from PIL import Image
import numpy as np
from fibers import comb, textile


class Fibers(unittest.TestCase):
    def test_opposite_hair_faces(self):
        p = np.array([[.04,1.7,.08]]*2)
        n = np.array([[0.,0.,1.],[0.,0.,-1.]])
        _, result = comb([p,n], True)
        np.testing.assert_allclose(result[0], -result[1])
        np.testing.assert_allclose(np.linalg.norm(result,axis=1),1,atol=1e-6)

    def test_unit_normal_and_linear_channels(self):
        color = Image.new('RGBA',(64,64),(75,55,43,0))
        color.paste((124,95,70,255),(16,0,44,64))
        n = Image.new('RGBA',(64,64),(128,128,255,255))
        orm = Image.new('RGBA',(32,32),(255,203,255,255))
        for part in ['head','body','opacity']:
            relief, packed = textile(color,n,orm,part)
            vectors = np.asarray(relief)[:,:,:3]/127.5-1
            np.testing.assert_allclose(np.linalg.norm(vectors,axis=2),1,atol=.008)
            self.assertGreater(np.ptp(vectors[:,:,0]),.01)
            self.assertTrue((np.asarray(packed)[:,:,[0,2,3]]==255).all())


if __name__=='__main__':
    unittest.main()
