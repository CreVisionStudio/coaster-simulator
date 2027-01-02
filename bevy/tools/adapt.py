"""Specialize the shared benchmark exporter for a movable camera and dynamic parts."""
from pathlib import Path
import sys
source = Path('../benchmark/capture.gd').read_text()
source = source[:source.index('# Record control layout')]
source = source[:source.index('\t# Conservative')] + source[source.index('\tvar a := mesh.surface_get_arrays'):]
source = source.replace('extends RefCounted', 'extends RefCounted\nvar part := 0')
source = source.replace('\tcontrols(park.overlay_panel, FileAccess.open(path + ".tsv", FileAccess.WRITE))','')
source = source.replace('file.store_32(2)', 'file.store_32(2)\n\tfile.store_32(part)')
source = source.replace('var basis := xf', 'var directions := PackedVector3Array()\n\tdirections.resize(n)\n\tvar basis := xf')
source = source.replace('light = 0.42 + 0.58 * maxf(0, normal.dot(sun))', 'directions[j] = normal')
source = source.replace('file.store_buffer(pos.to_byte_array())','file.store_buffer(pos.to_byte_array())\n\tfile.store_buffer(directions.to_byte_array())')
source = source.replace('img.clear_mipmaps()', '''img.clear_mipmaps()
	if maxi(img.get_width(),img.get_height()) > 512:
		var ratio := 512.0 / maxi(img.get_width(),img.get_height())
		img.resize(maxi(1,int(img.get_width()*ratio)),maxi(1,int(img.get_height()*ratio)),Image.INTERPOLATE_LANCZOS)''')
# Preserve scalar PBR settings without changing the material record size.
source = source.replace('file.store_32(int(mask))', 'file.store_32(surface_key(mat, mask))')
source += """
func scalar(mat, key, fallback: float) -> float:
	var v = mat.get_shader_parameter(key)
	return float(v) if v is float or v is int else fallback

func surface_key(mat, masked: bool) -> int:
	var rough := 0.8
	var metal := 0.0
	if mat is BaseMaterial3D:
		rough = mat.roughness
		metal = mat.metallic
	elif mat is ShaderMaterial:
		var fallback := 0.63 if mat.has_meta("wood_grain") else 0.71
		rough = scalar(mat, "rough_base", fallback) * scalar(mat, "rough_mul", 1.0)
		metal = scalar(mat, "metal_base", 0.0) * scalar(mat, "metal_mul", 1.0)
	return int(masked) | (roundi(clampf(rough,0.04,1.0)*31) << 1) | (roundi(clampf(metal,0.0,1.0)*31) << 6)
"""
source = source.replace('var meters = mat.get_shader_parameter', '''var shift = mat.get_shader_parameter("uv_offset")
		if shift is Vector2: offset = shift
		var meters = mat.get_shader_parameter''')
# Reproduce the source shaders' UV conventions before generating tangents.
# Ground uses a rectangular world tile. Wood boxes already have local
# metre coordinates, per-piece offsets and darker end-grain vertices.
source = source.replace('var tile := 0.0', '''var tile := 0.0
	var aspect := 0.0
	var bamboo := false
	var timber := false
	var axial := false
	var marking := false''')
source = source.replace('if meters is float: tile = meters', '''if meters is float: tile = meters
		# LINE_SHADER and ROOF_SHADER use a separate paint tint and an
		# implicit 2.2 m roof tile, respectively.
		var paint = mat.get_shader_parameter("paint_color")
		if paint is Color and mat.get_shader_parameter("paint_tex") is Texture2D:
			marking = true
			tint *= paint.srgb_to_linear()
			offset = Vector2.ONE * scalar(mat, "seed_v", 0.0)
		if mat.get_shader_parameter("course_axis") is float and tile <= 0.0:
			tile = 2.2
		var ratio = mat.get_shader_parameter("tile_aspect")
		if ratio is float: aspect = ratio
		timber = mat.has_meta("wood_grain") and tile > 0.0 and albedo is Texture2D
		bamboo = albedo is Texture2D and albedo.resource_path.begins_with("res://assets/bamboo/bamboo_")
		if timber:
			vc = a[Mesh.ARRAY_COLOR] != null
		if timber or bamboo:
			axial = scalar(mat, "uv_mode", 0.0) > 0.5''')
source = source.replace('if tile > 0.0:', '''if marking:
				uv[j] = Vector2(pos[j].x, pos[j].z) / 1.6
			elif bamboo:
				# BAMBOO_ROPE_SHADER selects one culm from the photograph.
				if axial:
					uv[j] = Vector2(0.406 + uv[j].x * 0.047, uv[j].y * 1.15)
				else:
					uv[j] = Vector2(0.406 + uv[j].y / 1.3, uv[j].x / 1.3)
			elif timber:
				uv[j] = Vector2(uv[j].y * 3.0, uv[j].x * 0.55) if axial else uv[j] / tile
			elif aspect > 0.0 and tile > 0.0:
				uv[j] = Vector2(pos[j].x / (tile * aspect), pos[j].z / tile)
			elif tile > 0.0:''')
# A reflection reverses the orientation before pack.py's engine conversion.
source = source.replace('if idx.size() % 3 != 0: return', '''if idx.size() % 3 != 0: return
	if xf.basis.determinant() < 0.0:
		for j in range(0, idx.size(), 3):
			var first := idx[j]
			idx[j] = idx[j + 2]
			idx[j + 2] = first''')
Path(sys.argv[1], 'capture.gd').write_text(source)

# Rebuild the lintel around the actual descending track (z near -19).
# Only the disposable export copy is edited. Keep the originals and ride poses.
path = Path(sys.argv[1], 'main.gd')
original = Path('../main.gd').read_text()
# The disposable headless scene never presents a frame. Finish its
# audio banks before bake.gd observes boot_done and exports the scene.
begin = original.index('\tawait _finish_boot()')
end = original.index('\n', original.index('\t_build_audio_deferred()', begin))
original = original[:begin] + '\t_build_audio()\n\tboot_done = true' + original[end:]
start = original.index('# broken stone arch over the drop')
end = original.index('# crumbling perimeter walls', start)
arch = original[start:end].replace('[-19.0, -24.0]', '[-16.5, -21.5]')
arch = arch.replace('2.6, az', '4.1, az').replace('1.35, 5.2, 1.35', '1.35, 8.2, 1.35')
arch = arch.replace('5.35, az', '8.35, az').replace('5.6, az', '8.6, az')
arch = arch.replace('5.95, -21.5', '8.95, -19.0')
path.write_text(original[:start] + arch + original[end:])

# The second station is exported independently from its replaceable track.
text = path.read_text()
a = text.index('\t_build_track_mesh_into(c2_root')
b = text.index('\n', text.index('off, 1)', a))
path.write_text(text[:a] + text[b:])

# Separate the configurable paint from fixed materials in the white variant.
text = path.read_text().replace('return _paint_mat(DECOR_COLORS[color_idx])', '''var paint := _paint_mat(Color.WHITE).duplicate()
		paint.set_meta("custom_paint", true)
		return paint''')
text = text.replace('match id:\n\t\t"statue":\n\t\t\t_statue', '''if color_idx >= 0:
		cloth_accent = accent
	match id:
		"statue":
			_statue''')
path.write_text(text)
capture = path.parent / 'capture.gd'
capture.write_text(capture.read_text().replace('file.store_32(part)', 'file.store_32(part + 1 if mat and mat.has_meta("custom_paint") else part)'))

# Preserve the mechanical underframe, opening, pivot nodes and ride transforms.
# Replace only the bench assembly in the temporary Godot scene.
text = path.read_text()
start = text.index('\tboxm(car, Vector3(0, 0.68, 0.32)')
end = text.index('\t# Bogies', start)
text = text[:start] + '\tcar.add_child(preload("res://coach.glb").instantiate())\n' + text[end:]
path.write_text(text)

# Rust sweeps both running tubes along the actual ride poses. Retain the
# sampling interval used below by the original spine and the cross ties.
text = path.read_text()
start = text.index('\tvar rail_mesh := CylinderMesh.new()', text.index('func _build_track_mesh_into'))
end = text.index('\t# Cross ties:', start)
path.write_text(text[:start] + '\tvar step := 0.32\n\tvar count := int(length / step)\n' + text[end:])

# Both layouts have the same roof geometry, translated by the station offset.
text = path.read_text()
hook = 'func _station_roof_underside(parent: Node, off: Vector3) -> void:\n'
assert text.count(hook) == 1
text = text.replace(hook, hook + '\t_canopy_fittings(parent, off + Vector3.UP * PLATFORM_Y)\n')
path.write_text(text + Path('tools/station.inc').read_text())

# Preserve original source names offline for matching PBR maps.
text = capture.read_text()
tag = '\tfile.store_32(1)\n'
assert text.count(tag) == 1
capture.write_text(text.replace(tag, tag + '\tfile.store_pascal_string(tex.resource_path)\n'))

# Distinguish palms from bushes even when both use the same hedge texture.
text = path.read_text()
hook = 'm.shader = _palm_frond_shader\n'
assert text.count(hook) == 1
path.write_text(text.replace(hook, hook + '\tm.set_meta("palm_frond", true)\n'))
text = capture.read_text()
capture.write_text(text.replace('return int(masked) |',
    'return (4096 if mat and mat.has_meta("palm_frond") else 0) | int(masked) |'))

# Extra geometry is authored only in the offline copy. Both color variants
# go through the same construction, including the paintable accent material.
text = path.read_text()
hook = '\tif with_base:\n\t\t_add_decor_base_ring(root, _decor_feet(id))'
assert text.count(hook) == 1
text = text.replace(hook, '\t_finish_prop(root, id, accent)\n' + hook)
path.write_text(text + Path('tools/props.inc').read_text())

# Fittings share the existing hierarchy. Reuse the exported button positions.
text = path.read_text()
hook = '\nfunc _panel_button_enabled('
assert text.count(hook) == 1
text = text.replace(hook, '\t_panel_fittings(root, console_c, slope)\n' + hook)
for prefix in ['', 'c2_']:
    hook = '\t' + prefix + 'gate_pivots.append({"pivot": pivot, "sign": -dir_sign * side, "side": side})'
    assert text.count(hook)==1
    text = text.replace(hook,'\t_leaf_fittings(pivot, dir_sign, lw, '+('true' if prefix else 'false')+')\n'+hook)
path.write_text(text + Path('tools/hardware.inc').read_text())

# Isolate shop meshes so rounding never traverses the entire park.
text = path.read_text()
for start, end, anchor, detail in [
    ('var fs := Vector3(17.5', 'func _build_ruins()', 'fs', '_snack_trim'),
    ('var sp := Vector3(-17.2, 0, 15.8)', '_crate(Vector3(-13.2', 'sp', '_goods_trim'),
]:
    i = text.index('\t' + start)
    j = text.index(end, i)
    block = text[i:j].rstrip().replace('boxm(self,', 'boxm(shop_root,').replace('cylm(self,', 'cylm(shop_root,')
    text = (text[:i] + '\tvar shop_root := Node3D.new()\n\tadd_child(shop_root)\n' + block
            + f'\n\t{detail}(shop_root, {anchor})\n\t_finish_solids(shop_root)\n\n'
            + ('\t' if anchor == 'sp' else '') + text[j:])
path.write_text(text + Path('tools/shops.inc').read_text())

text = path.read_text()
for fn, angle in [('_building', '0.0'), ('_detail_building', 'rot_y')]:
    start = text.index('func ' + fn + '(')
    offset = text.index('\t# facade shader', start)
    text = text[:offset] + f'\t_city_trim(pos, w, h, d, {angle}, base)\n' + text[offset:]
path.write_text(text + Path('tools/city.inc').read_text())

text = path.read_text()
def change_in(fn, before, after):
    global text
    begin = text.index('func ' + fn + '(')
    end = text.index('\nfunc ', begin)
    block = text[begin:end]
    assert before in block, (fn, before)
    text = text[:begin] + block.replace(before, after) + text[end:]

change_in('_detail_mesh', 'match kind:', '''match kind:
		"outcrop", "shrub", "bloom", "blade", "lance":
			mesh = _botanic_mesh(kind)''')
for name, kind in [('bush', 'shrub'), ('hedge', 'shrub'), ('rock', 'outcrop')]:
    change_in('_detail_' + name, '"sphere"', '"' + kind + '"')
change_in('_detail_grass', '"box"', '"blade"')
change_in('_detail_flower', '"box"', '"cyl"')
change_in('_detail_flower', '"sphere", pos + Vector3(cos', '"lance", pos + Vector3(cos')
change_in('_detail_flower', '"sphere", pos + Vector3(0, h + 0.06', '"bloom", pos + Vector3(0, h + 0.02')
change_in('_oss_tree', '_override_tree_foliage(inst)', '_forest_finish(inst,name)\n\t_override_tree_foliage(inst)')
change_in('_build_kenney_nature', 'if pick.contains("flower"):', '_forest_finish(kinst,pick)\n\t\t\tif pick.contains("flower"):')

# Sculpt the fixed stones and palms too, including the secondary ride.
for fn in ('_rock', '_rock_at'):
    change_in(fn, 'spherem(', '_outcrop(')
change_in('_detail_mesh', 'match kind:', '''match kind:
		"palm_stem":
			var stem := CylinderMesh.new()
			stem.top_radius = 0.38
			stem.bottom_radius = 0.62
			stem.height = 1.0
			stem.radial_segments = 20
			mesh = stem''')
change_in('_detail_palm', '_detail_part("cyl"', '_detail_part("palm_stem"')
change_in('_palm', 'beam(self, pos + Vector3(0, 0.1, 0), top, 0.15 * sc, MATS["bark"], 10)',
          '''var stem := beam(self, pos + Vector3(0, 0.1, 0), top, 0.15 * sc, MATS["bark"], 20)
	if stem.mesh is CylinderMesh:
		stem.mesh.top_radius = 0.118*sc
		stem.mesh.bottom_radius = 0.185*sc''')
# The camera skybox replaces the solid cloud meshes.
cloud_call = '\t_build_clouds(cloud_puffs)'
assert text.count(cloud_call) == 1
text = text.replace(cloud_call, '')
path.write_text(text + Path('tools/nature.inc').read_text())

# Preserve the physical bar number in the upper bits of the surface key.
# The exporter would otherwise merge both lamps into the red body material.
train = path.read_text()
tag = 'lamp_mat.emission_enabled = true'
assert train.count(tag) == 1
path.write_text(train.replace(tag, 'lamp_mat.set_meta("bar_lamp", ci * 2 + si + 1)\n\t\t\t' + tag))
shader = capture.read_text()
tag = 'return (4096 if mat'
assert shader.count(tag) == 1
capture.write_text(shader.replace(tag, 'return ((int(mat.get_meta("bar_lamp", 0)) << 16) if mat else 0) | (4096 if mat'))

# The headless Godot renderer returns identity from get_instance_transform.
# Record the original commands while generating track hardware, before they
# reach the renderer. Only the disposable bake scene needs this extra state.
text = path.read_text()
start = text.index('func _build_track_mesh_into(')
end = text.index('\nfunc ', start + 1)
track = text[start:end]
for name in ('smm', 'pmm', 'fmm'):
    call = name + '.set_instance_transform('
    assert track.count(call) == 1
    track = track.replace(call, '_record_track_transform(' + name + ', ')
assert track.count('fmm.set_instance_color(') == 1
track = track.replace('fmm.set_instance_color(', '_record_track_color(fmm, ')
path.write_text(text[:start] + track + text[end:] + '''
func _record_track_transform(mm: MultiMesh, index: int, xf: Transform3D):
	if not mm.has_meta("track_transforms"):
		mm.set_meta("track_transforms", {})
	mm.get_meta("track_transforms")[index] = xf

func _record_track_color(mm: MultiMesh, index: int, tint: Color):
	if not mm.has_meta("track_colors"):
		mm.set_meta("track_colors", {})
	mm.get_meta("track_colors")[index] = tint
''')
text = capture.read_text()
tag = 'var n := mm.visible_instance_count'
assert text.count(tag) == 1
text = text.replace(tag, tag + '''
		var transforms: Dictionary = mm.get_meta("track_transforms", {})
		var colors: Dictionary = mm.get_meta("track_colors", {})''')
for kind, values in [('transform', 'transforms'), ('color', 'colors')]:
    call = f'mm.get_instance_{kind}(j)'
    assert text.count(call) == 1
    text = text.replace(call, f'({values}[j] if not {values}.is_empty() else {call})')
capture.write_text(text)

# The support-foot shader paints dirt procedurally and encodes a seed in
# alpha. Bake a soil texture and radial tint instead of white opaque disks.
text = path.read_text()
tag = 'fnode.material_override = _prop_base_material()'
assert text.count(tag) == 1
path.write_text(text.replace(tag, '''var soil := StandardMaterial3D.new()
		soil.albedo_texture = load("res://assets/ground/dirt_paint.jpg")
		soil.roughness = 0.94
		soil.set_meta("track_soil", true)
		fnode.material_override = soil'''))
text = capture.read_text()
tag = 'var c := tint'
assert text.count(tag) == 1
capture.write_text(text.replace(tag, '''var c := tint
		if mat and mat.has_meta("track_soil"):
			var radius := smoothstep(0.35, 1.0, uv[j].y)
			c *= Color(0.52, 0.46, 0.39).lerp(Color(0.43, 0.74, 0.28), radius)
			c.a = 1.0
			uv[j] = Vector2(pos[j].x, pos[j].z) / 1.6'''))
