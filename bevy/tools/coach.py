"""Blender 4.3, metres. X across, Y forward, Z up. Export a single carriage kit."""
import sys
import bpy
import bmesh
from mathutils import Matrix, Vector
from math import pi

bpy.ops.wm.read_factory_settings(use_empty=True)
mesh = bpy.data.meshes.new("Expedition")
bm = bmesh.new()


def finish(name, rgb, rough, metal=0.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF").inputs
    bsdf["Base Color"].default_value = (*rgb, 1)
    bsdf["Metallic"].default_value = metal
    bsdf["Roughness"].default_value = rough
    mesh.materials.append(m)
    return len(mesh.materials) - 1


hide = finish("Saddle", (.23, .056, .021), .48)
welt = finish("Caramel piping", (.56, .23, .065), .43)
rubber = finish("Urethane", (.023, .019, .018), .68)
brass = finish("Brushed brass", (.91, .52, .16), .29, .54)
steel = finish("Nickel", (.57, .61, .64), .25, .64)
enamel = finish("Petrol enamel", (.013, .105, .116), .26, .2)


def block(mat, p, size, radius, tilt=0, segments=2):
    piece = bmesh.new()
    bmesh.ops.create_cube(piece, size=1)
    bmesh.ops.scale(piece, vec=Vector(size), verts=list(piece.verts))
    bmesh.ops.bevel(piece, geom=list(piece.edges), offset=radius,
                    segments=segments, affect='EDGES', profile=.5)
    rot = Matrix.Rotation(tilt, 3, 'X')
    mapping = {v: bm.verts.new(rot @ v.co + Vector(p)) for v in piece.verts}
    for f in piece.faces:
        face = bm.faces.new([mapping[v] for v in f.verts])
        face.material_index = mat
        face.smooth = True
    piece.free()


for side in (-1, 1):
    x = side * .36
    block(rubber, (x, -.32, .68), (.642, .566, .119), .05)
    block(hide, (x, -.32, .709), (.613, .55, .081), .039, segments=4)
    block(welt, (x, -.32, .696), (.626, .556, .012), .005)
    block(rubber, (x, -.666, 1.026), (.596, .126, .675), .06, .10, 4)
    for j in range(5):
        block(hide, (x + j*.091 - .182, -.589, .951), (.09, .118, .408), .032, .10)
    for edge in (-1, 1):
        u = x + edge*.265
        block(hide, (u, -.55, .95), (.096, .205, .45), .046, .1, 4)
        block(welt, (u, -.451, .95), (.009, .012, .38), .004, .1)
        block(steel, (x + edge*.135, -.724, .97), (.035, .035, .514), .009, .1)
    block(hide, (x, -.631, 1.254), (.487, .176, .207), .075, .1, 5)
    block(welt, (x, -.614, 1.254), (.491, .012, .207), .005, .1)
    # Capped gunwales, pinstripes and recessed side panels clear the entry gap.
    for center, length in ((.56, 1.04), (-.88, .40)):
        block(rubber, (side*.73, center, .894), (.129, length, .097), .037, segments=4)
        block(brass, (side*.792, center, .885), (.009, length-.045, .014), .004)
        block(enamel, (side*.779, center, .739), (.032, length-.02, .164), .015)
        for z in (.676, .802):
            block(brass, (side*.796, center, z), (.007, length-.045, .009), .003)
        for end in (-1, 1):
            y = center + end*(length/2-.055)
            block(brass, (side*.79, y, .351), (.036, .057, .593), .011)
            for z in (.1, .331, .588):
                block(steel, (side*.813, y, z), (.014, .026, .026), .005, pi/4)
    for j in range(8):
        block(steel, (side*.575, -.04-j*.086, -.253), (.164, .024, .012), .004)
block(rubber, (0, -.3, .821), (.076, .492, .333), .037)
for y in (-1.129, 1.129):
    block(enamel, (0, y, .74), (1.53, .025, .164), .012)
    for z in (.676, .802):
        block(brass, (0, y*1.012, z), (1.5, .007, .009), .003)

bm.to_mesh(mesh)
bm.free()
assert not mesh.validate()
# Weight the flats above narrow fillets so large panels stay planar.
mesh.update()
obj = bpy.data.objects.new("Coach", mesh)
bpy.context.collection.objects.link(obj)
bpy.context.view_layer.objects.active = obj
modifier = obj.modifiers.new("Panel normals", "WEIGHTED_NORMAL")
modifier.mode = "FACE_AREA_WITH_ANGLE"
modifier.weight = 40
bpy.ops.object.modifier_apply(modifier=modifier.name)
bpy.ops.wm.save_as_mainfile(filepath=sys.argv[-2])
bpy.ops.export_scene.gltf(filepath=sys.argv[-1], export_format='GLB')
