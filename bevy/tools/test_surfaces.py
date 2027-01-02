import unittest
from io import BytesIO
import numpy as np
from PIL import Image
from surfaces import palm_frond, detail, tangents, curve_normals, mip_chain


class SurfaceTest(unittest.TestCase):
    def test_solid_winding_requires_unanimous_normals(self):
        from pack import align_solid_faces
        pos = np.array([[0,0,0],[1,0,0],[0,1,0],[0,2,0]], 'f4')
        normals = np.array([[0,0,127]]*3+[[0,0,-127]], 'i1')
        idx = np.array([0,2,1, 0,3,1, 0,0,1], '<u4')
        fixed = align_solid_faces(pos, normals, idx)
        np.testing.assert_array_equal(fixed, [1,2,0, 0,3,1, 0,0,1])
        np.testing.assert_array_equal(align_solid_faces(pos, normals, fixed), fixed)

    def test_shrub_verges_stay_outside_the_play_area(self):
        from pack import perimeter_shrubs, verge_understory
        groups = list(perimeter_shrubs()) + list(verge_understory())
        self.assertGreater(len(groups),20)
        for (p,n,uv,c,idx), other in zip(groups,list(perimeter_shrubs()) + list(verge_understory())):
            np.testing.assert_array_equal(p,other[0])
            self.assertTrue(((p[:,2]<-57)|(p[:,2]>34)).all())
            self.assertTrue((p[::4,1]<0).all())
            self.assertTrue((p[1::4,1]>.4).all())
            self.assertEqual(len(p),len(c))
            self.assertEqual(len(p),len(uv))
            a,b,d = p[idx].transpose(1,0,2)
            self.assertTrue((np.sum(np.cross(b-a,d-a)*n[idx[:,0]],axis=1)>0).all())

    def test_ground_relief_is_periodic_and_normalized(self):
        from surfaces import ground_relief
        normal = Image.new('RGBA',(16,16),(128,128,255,255))
        mask = np.full((16,16),255,'u1')
        mask[0,:] = 60
        for stone in (False,True):
            out = np.asarray(ground_relief(normal,Image.fromarray(mask),stone))
            shifted = ground_relief(normal,Image.fromarray(np.roll(mask,7,0)),stone)
            np.testing.assert_array_equal(np.roll(out,7,0),np.asarray(shifted))
            self.assertGreater(np.ptp(out[:,:,1]),15)
            vec = out[:,:,:3]/127.5-1
            np.testing.assert_allclose(np.linalg.norm(vec,axis=2),1,atol=.008)
            self.assertTrue((vec[:,:,2]>0).all())

    def test_ground_seams_scatter_highlights(self):
        from pathlib import Path
        from surfaces import companions
        root = Path(__file__).resolve().parents[2]
        _, orm = companions(root, 'res://assets/ground/cobble_paint.jpg')
        with Image.open(root/'assets/ground/cobble_ao.jpg') as src:
            src.thumbnail(orm.size, Image.Resampling.LANCZOS)
            ao = np.asarray(src.convert('L'))
        packed = np.asarray(orm)
        self.assertTrue(np.all(packed[:, :, 0] <= ao))
        self.assertTrue(np.any(packed[:, :, 0] < ao))
        self.assertTrue(np.all(packed[:, :, 1] >= 255 - ao*.4 - 1))
        self.assertTrue(np.all(packed[:, :, 2:] == 255))

    def test_iron_retains_oxidised_and_exposed_areas(self):
        from pathlib import Path
        from surfaces import companions
        root = Path(__file__).resolve().parents[2]
        _, orm = companions(root, 'res://assets/metal/iron_color.jpg')
        low, high = orm.getchannel('B').getextrema()
        self.assertLess(low, 20)
        self.assertGreater(high, 235)
        self.assertEqual(orm.getchannel('A').getextrema(), (255, 255))

    def test_scanned_metal_finishes(self):
        from pathlib import Path
        from surfaces import companions
        root = Path(__file__).resolve().parents[2]
        for name in ('brass', 'rail', 'iron'):
            _, orm = companions(root, f'res://assets/metal/{name}_color.jpg')
            values = np.asarray(orm)
            rough, metal = values[:,:,1], values[:,:,2]
            self.assertGreaterEqual(rough.min(), 130)
            self.assertGreater(np.ptp(rough), 35)
            if name == 'iron':
                self.assertGreater(rough[metal<10].mean(), rough[metal>245].mean())

    def test_shared_course_mips(self):
        from pack import material
        from struct import pack
        catalog = []
        a = Image.new('RGBA', (8, 8), 'red')
        b = Image.new('RGBA', (8, 8), 'blue')
        full, compact = BytesIO(), BytesIO()
        for image in (a, a, b):
            material(full, image, False, None, None, catalog, True)
        material(compact, b, False, None, None, catalog)
        self.assertEqual(compact.getvalue(), pack('<II', 3, 2))
        material(compact, b, False, a, None, catalog)
        self.assertEqual(compact.getvalue()[8:12], pack('<I', 1))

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

    def test_palm_rows_are_staggered_and_taper_outward(self):
        for size in (256, 512):
            card = palm_frond(Image.new('RGBA', (8, 8), 'green'), size)
            visible = np.asarray(card)[:, :, 3] >= 108
            row = size//2 + int(.08*size)
            self.assertGreater(np.mean(visible[row] != visible[-1-row]), .20)
            self.assertLess(visible[int(.85*size)].mean(),
                            visible[int(.65*size)].mean() * .5)
            self.assertTrue(.30 < visible.mean() < .55)
            # Leaflet bases overlap in groups but retain individual gaps.
            bases = visible[int(.60*size), size//5:-size//5]
            edges = np.flatnonzero(np.diff(bases))
            self.assertGreater(len(edges), 12)
            self.assertGreater(np.diff(edges).max(), .05*size)

    def test_secondary_sprays_stay_on_their_own_bough(self):
        from pack import pine_sprays
        quad = np.array([[0,2,-.1],[0,2,.1],[2,1,-.1],[2,1,.1]], '<f4')
        pos = np.vstack([quad,quad+10]).view('u1')
        uv = np.array([[0,1],[1,1],[0,0],[1,0]]*2, '<f4').view('u1')
        packed = [pos, np.zeros((8,3),'u1'), uv, np.full((8,4),255,'u1')]
        indices = np.array([0,1,2,2,1,3,4,5,6,6,5,7],'<u4')
        data, tris = pine_sprays(packed,indices)
        self.assertEqual([len(a) for a in data], [20]*4)
        self.assertEqual(tris.dtype,indices.dtype)
        self.assertEqual(tris.max(),19)
        original = data[0].view('<f4')
        for i in range(2):
            start = 8+6*i
            np.testing.assert_allclose(original[start:start+2].mean(axis=0),
                                       [10*i,2+10*i,10*i], atol=.00001)
        np.testing.assert_array_equal(tris[:12],indices)

    def test_carriage_contacts_preserve_exposed_surfaces_and_lenses(self):
        from pack import carriage_finish
        p = np.array([[0,0,0], [.16,0,0], [0,0,.16]], dtype='f4')
        normal = np.tile([0,127,0],(3,1))
        colors = np.tile([184,119,78,255],(3,1)).astype('u1')
        idx = np.arange(3)
        parts = [(p,normal,colors,idx,0),
                 (p+[0,.055,0],normal,colors,idx,0),
                 (p,normal,colors,idx,1<<16)]
        bottom,top,lens = carriage_finish(parts)
        self.assertTrue((bottom[:,:3]<top[:,:3]).any())
        np.testing.assert_array_equal(lens,colors)
        np.testing.assert_array_equal(top,colors)
        np.testing.assert_array_equal(bottom[:,3],colors[:,3])

    def test_crown_forks_keep_attachment_and_skip_shrubs(self):
        from pack import crown_tips
        p = np.array([[-.5,3.5,0],[.5,4.5,0],[.5,3.5,0],[-.5,4.5,0]],'<f4')
        uv = np.array([[0,1],[1,0],[1,1],[0,0]],'<f4')
        streams = [p.view('u1'),np.tile([0,0,127],(4,1)).astype('i1').view('u1'),
                   uv.view('u1'),np.full((4,4),200,'u1')]
        idx = np.array([2,1,0,1,3,0],'<u4')
        packed,tri = crown_tips(streams,idx)
        self.assertEqual(tri.tolist(),idx.tolist()+(idx+4).tolist())
        points = packed[0].view('<f4')
        np.testing.assert_allclose(points[[4,6]].mean(0),[0,4.17,0],atol=1e-6)
        np.testing.assert_array_equal(points[:4],p)
        np.testing.assert_array_equal(packed[2][4:],streams[2])
        p[:,1] -= 3
        self.assertEqual(crown_tips(streams,idx)[1].size,6)

    def test_palm_drape_pins_rib_and_base(self):
        from pack import drape_palms
        uv = np.array([(x,y) for x in (0,.5) for y in (0,.5,1)],'<f4')
        pos = np.column_stack([uv[:,0],np.zeros(6,'f4'),uv[:,1]])
        normals = np.tile([0,127,0],(6,1)).astype('i1')
        rgba = np.full((6,4),180,'u1')
        result = drape_palms([pos.view('u1'), normals, uv.view('u1'), rgba],
                             np.array([0,1,3,3,1,4,1,2,4,4,2,5]))
        points = result[0].view('<f4')
        np.testing.assert_array_equal(points[[0,1,2,4]],pos[[0,1,2,4]])
        self.assertTrue((points[[3,5],1]<0).all())
        np.testing.assert_allclose(np.linalg.norm(result[1].view('i1'),axis=1),127,atol=1)
        np.testing.assert_array_equal(result[3][:,3],rgba[:,3])

    def test_pine_curl_keeps_roots_and_updates_normals(self):
        from pack import twist_pines
        pos = np.array([[0,2,-.1],[0,2,.1],[2,1,-.1],[2,1,.1]], '<f4')
        uv = np.array([[0,1],[1,1],[0,0],[1,0]], '<f4')
        result = twist_pines([pos.view('u1'), np.tile([0,127,0],(4,1)).astype('i1'),
                              uv.view('u1'),np.full((4,4),255,'u1')],np.array([0,1,2,2,1,3]))
        points = result[0].view('<f4')
        np.testing.assert_array_equal(points[:2],pos[:2])
        self.assertNotEqual(points[2,1],points[3,1])
        np.testing.assert_allclose(np.linalg.norm(result[1].view('i1'),axis=1),127,atol=1)
        np.testing.assert_array_equal(result[2],uv.view('u1'))

    def test_pine_cutout_keeps_stem_color_and_existing_gaps(self):
        from surfaces import shape_pine
        card = Image.new('RGBA', (256, 256), (33, 84, 12, 255))
        card.putpixel((130, 135), (33, 84, 12, 0))
        shape_pine(card)
        data = np.asarray(card)
        self.assertTrue((data[:, :, :3] == [33, 84, 12]).all())
        self.assertEqual(data[135, 130, 3], 0)
        self.assertTrue((data[:, 128, 3] == 255).all())
        for column in (78, 177):
            visible = data[90:190, column, 3] >= 108
            self.assertGreater(np.count_nonzero(np.diff(visible)), 5)

    def test_leaf_clusters_preserve_coverage_and_bend_outwards(self):
        from surfaces import shade_leaf_cluster, bend_leaf_normals
        card = Image.new('RGBA', (65, 65), (100, 120, 80, 0))
        card.paste((100, 120, 80, 255), (8, 8, 57, 57))
        shaded = np.asarray(shade_leaf_cluster(card))
        np.testing.assert_array_equal(shaded[:, :, 3], np.asarray(card)[:, :, 3])
        self.assertLess(shaded[32, 32, 1], shaded[32, 8, 1])
        flat = Image.new('RGBA', (65, 65), (128, 128, 255, 255))
        normal = np.asarray(bend_leaf_normals(flat))[:, :, :3]/127.5 - 1.
        np.testing.assert_allclose(np.linalg.norm(normal, axis=2), 1, atol=.007)
        self.assertLess(normal[32, 0, 0], 0)
        self.assertGreater(normal[32, -1, 0], 0)
        self.assertLess(normal[0, 32, 1], 0)
        self.assertGreater(normal[-1, 32, 1], 0)
        curled = np.asarray(bend_leaf_normals(flat, card.getchannel('A')))
        self.assertLess(curled[32, 8, 0], np.asarray(bend_leaf_normals(flat))[32, 8, 0])
        self.assertGreater(curled[32, 56, 0], np.asarray(bend_leaf_normals(flat))[32, 56, 0])

    def test_linear_maps_are_optional(self):
        img = Image.new('RGBA', (4,2))
        for flags in range(4):
            buf = BytesIO()
            detail(buf, img if flags & 1 else None, img if flags & 2 else None)
            self.assertEqual(buf.getvalue()[0], flags)
            self.assertEqual(buf.tell(), 4 + flags.bit_count() * (12 + (8+2+1)*4))


class MaterialDetailTest(unittest.TestCase):
    def test_packed_faces_keep_winding_and_seams(self):
        from pack import indexed_faces
        faces = np.array([[0,1,2], [1,2,0], [0,2,1], [1,1,1], [3,1,2]], dtype='<u4')
        meshes = [(bytes(48), None, None, None, faces)]
        np.testing.assert_array_equal(indexed_faces(meshes, np.arange(4,dtype='<u4')),
                                      faces[[0,2,4]])

    def test_window_atlas_keeps_rotated_panes_in_one_tile(self):
        from pack import window_atlas, window_uv
        atlas = np.asarray(window_atlas())
        self.assertEqual(atlas.shape, (512, 512, 4))
        self.assertTrue((atlas[:,:,3] == 255).all())
        tiles = atlas.reshape(4,128,4,128,4).transpose(0,2,1,3,4)
        self.assertEqual(len({tile.tobytes() for row in tiles for tile in row}),16)
        corners = [[-1,1,-1], [1,1,1], [-1,0,-1], [1,0,1]]
        pos = np.array(corners*6, dtype='f4')
        normal = np.tile([-90,0,90], (24,1))
        uv = window_uv(pos, normal)
        self.assertTrue(((uv>0)&(uv<1)).all())
        self.assertTrue((np.floor(4*uv) == np.floor(4*uv[0])).all())
        np.testing.assert_allclose(np.ptp(uv,axis=0), [.245,.245], atol=1e-5)
        # The real box export interleaves front and back on each row.
        points = np.repeat(pos[:12], 2, axis=0)
        normal[1::2] *= -1
        uv = window_uv(points, normal)
        np.testing.assert_allclose(np.ptp(uv[::2],axis=0), [.245,.245], atol=1e-5)
        self.assertLess(uv[0,1], uv[4,1])

    def test_bench_braces_meet_leg_and_both_slats(self):
        from pack import bench_supports
        from itertools import product
        pts = np.array(list(product([-.04,.04],[0,.46],[25.325,25.875]))*3,'<f4')
        normals = np.tile([0,127,0],(24,1)).astype('i1').view('u1')
        packed = [pts.view('u1'),normals,np.zeros((24,8),'u1'),np.full((24,4),255,'u1')]
        faces = np.tile([0,1,2,2,1,3],6).astype('<u4')
        data, tri = bench_supports(packed,faces)
        self.assertEqual(tri.size,3*faces.size)
        self.assertLess(tri.max(),len(data[0]))
        brace = data[0].view('<f4')[24:48]
        self.assertLess(brace[:,1].min(),.46)
        self.assertGreater(brace[:,1].max(),1.02)
        # Transform back to a horizontal section of the leaning post.
        depth = brace[:,2]+(brace[:,1]-.78)*.05/.24
        self.assertGreater(depth.max(),25.3-.025)
        self.assertLess(depth.max(),25.3)
        pts[:,2] -= 25.6
        self.assertEqual(bench_supports(packed,faces)[1].size,faces.size)

    def test_pane_transmission_preserves_alpha_and_saturates(self):
        from pack import pane_transmission
        colors = np.array([[10,20,30,177],[250,140,120,255]],dtype='u1')
        np.testing.assert_array_equal(pane_transmission(colors),
                                      [[68,88,108,177],[255,255,255,255]])

    def test_window_tint_preserves_other_materials(self):
        from pack import city_glass
        pos = np.array([[0, 0, 0], [0, 20, 0], [0, 20, 0]])
        rgba = np.array([[14,25,33,255], [14,25,33,255], [12,12,12,255]], dtype='u1')
        result = city_glass(pos, rgba)
        self.assertGreater(result[1, 2], result[0, 2])
        np.testing.assert_array_equal(result[2], rgba[2])
        np.testing.assert_array_equal(result[:, 3], rgba[:, 3])

    def test_srgb_mips_average_light_not_codes(self):
        image = Image.new('RGBA', (2,1), 'black')
        image.putpixel((1,0), (255,255,255,255))
        for albedo, expected in [(True,188), (False,128)]:
            out = BytesIO()
            mip_chain(out, image, albedo=albedo)
            self.assertEqual(out.getvalue()[12:20], image.tobytes())
            self.assertEqual(out.getvalue()[-4:], bytes([expected]*3+[255]))

    def test_timber_filter_wraps_without_changing_alpha(self):
        from surfaces import timber_grain
        pixels = np.full((64, 64, 4), 120, dtype='u1')
        pixels[:, :5, :3] = 160
        def grain(data):
            return np.asarray(timber_grain(Image.fromarray(data)))
        result = grain(pixels)
        self.assertGreater(result[0, 0, 0], 160)
        self.assertLess(result[0, -1, 0], 120)
        np.testing.assert_array_equal(result[:, :, 3], pixels[:, :, 3])
        np.testing.assert_array_equal(np.roll(result, 23, axis=1), grain(np.roll(pixels, 23, axis=1)))

    def test_station_scans_and_foliage(self):
        from pathlib import Path
        from surfaces import surface_color, companions
        fallback = Image.new("RGBA", (4, 4))
        for name, size in [
            ("ground/cobble_paint.jpg", (1024, 2048)),
            ("wood/deck_paint.jpg", (1024, 1024)),
            ("foliage/leafcard_paint.png", (1024, 1024)),
        ]:
            path = "res://assets/" + name
            color = surface_color(Path(".."), path, fallback)
            self.assertEqual(color.size, size)
            if "card" in name:
                self.assertEqual(color.getchannel("A").getextrema(), (0, 255))
            normal, _ = companions(Path(".."), path)
            self.assertEqual(max(normal.size), 1024)
            self.assertEqual(normal.width * color.height, color.width * normal.height)

    def test_missing_scan_preserves_embedded_image(self):
        from pathlib import Path
        from surfaces import surface_color
        original = Image.new("RGBA", (16, 8))
        self.assertIs(surface_color(Path(".."), "res://assets/wood/missing_paint.jpg", original), original)


if __name__ == '__main__':
    unittest.main()
