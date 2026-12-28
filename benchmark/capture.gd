extends RefCounted
# Bake the visible park into one identical test input for both engines.
# All geometry is world-space. Lighting is baked into linear vertex colors.
var file: FileAccess
var textures := {}
var view: Transform3D
var slopes: Vector2
var surfaces := 0
var triangles := 0
var sun := Vector3(0.4, 0.8, 0.3).normalized()
var camera: Camera3D

func vector(v: Vector3):
	file.store_buffer(PackedVector3Array([v]).to_byte_array())

func capture(park, path: String):
	camera = park.camera
	# Headless displays can be 64x64. Use the actual replay aspect ratio.
	view = camera.global_transform.affine_inverse()
	slopes = Vector2(1280.0 / 720.0, 1.0) * tan(deg_to_rad(camera.fov * 0.5))
	controls(park.overlay_panel, FileAccess.open(path + ".tsv", FileAccess.WRITE))
	file = FileAccess.open(path, FileAccess.WRITE)
	file.store_32(0x314b5250)
	var t := camera.global_transform
	vector(t.origin)
	vector(-t.basis.z)
	vector(t.basis.y)
	file.store_float(deg_to_rad(camera.fov))
	file.store_float(camera.near)
	file.store_float(camera.far)
	visit(park)
	file.store_32(0)
	file.close()
	print("CAPTURE ", surfaces, " surfaces ", triangles, " triangles ", textures.size(), " textures ", t.origin)

func visit(node):
	if node is Node3D and not node.is_visible_in_tree():
		return
	if node is MeshInstance3D and node.mesh:
		var distance := camera.global_position.distance_to(node.global_position)
		if node.visibility_range_end > 0 and distance > node.visibility_range_end:
			return
		for i in node.mesh.get_surface_count():
			surface(node.mesh, i, node.global_transform, node.get_active_material(i))
	elif node is MultiMeshInstance3D and node.multimesh:
		var mm: MultiMesh = node.multimesh
		var n := mm.visible_instance_count
		for j in (mm.instance_count if n < 0 else n):
			var xf: Transform3D = node.global_transform * mm.get_instance_transform(j)
			for i in mm.mesh.get_surface_count():
				var mat = node.material_override if node.material_override else mm.mesh.surface_get_material(i)
				surface(mm.mesh, i, xf, mat, mm.get_instance_color(j) if mm.use_colors else Color.WHITE)
	for child in node.get_children():
		visit(child)

func texture_id(tex):
	if not tex: return 0
	if textures.has(tex): return textures[tex]
	var img: Image = tex.get_image()
	if not img: return 0
	if img.is_compressed() and img.decompress() != OK: return 0
	img.clear_mipmaps()
	img.convert(Image.FORMAT_RGBA8)
	file.store_32(1)
	file.store_32(img.get_width())
	file.store_32(img.get_height())
	file.store_buffer(img.get_data())
	textures[tex] = textures.size() + 1
	return textures[tex]

func surface(mesh: Mesh, i: int, xf: Transform3D, mat, tint := Color.WHITE):
	if mesh is ArrayMesh and mesh.surface_get_primitive_type(i) != Mesh.PRIMITIVE_TRIANGLES: return
	if absf(xf.basis.determinant()) < 1e-10: return
	# Conservative camera-space box test for the fixed replay view.
	var bounds := view * xf * mesh.get_aabb()
	var depth := -bounds.position.z
	if depth < camera.near or -bounds.end.z > camera.far: return
	if bounds.position.x > depth * slopes.x or bounds.end.x < -depth * slopes.x: return
	if bounds.position.y > depth * slopes.y or bounds.end.y < -depth * slopes.y: return
	var a := mesh.surface_get_arrays(i)
	if a.is_empty() or not a[Mesh.ARRAY_VERTEX]: return
	var pos: PackedVector3Array = xf * a[Mesh.ARRAY_VERTEX]
	var n := pos.size()
	var normals = a[Mesh.ARRAY_NORMAL]
	var uv := PackedVector2Array()
	if a[Mesh.ARRAY_TEX_UV] != null: uv = a[Mesh.ARRAY_TEX_UV]
	else: uv.resize(n)
	var idx := PackedInt32Array()
	if a[Mesh.ARRAY_INDEX] != null: idx = a[Mesh.ARRAY_INDEX]
	else:
		idx.resize(n)
		for j in n: idx[j] = j
	if idx.size() % 3 != 0: return
	var tex := 0
	var vc := false
	var scale := Vector2.ONE
	var offset := Vector2.ZERO
	var mask := false
	var tile := 0.0
	if mat is BaseMaterial3D:
		tint *= mat.albedo_color.srgb_to_linear()
		vc = mat.vertex_color_use_as_albedo and a[Mesh.ARRAY_COLOR] != null
		tex = texture_id(mat.albedo_texture)
		mask = mat.transparency != BaseMaterial3D.TRANSPARENCY_DISABLED
		scale = Vector2(mat.uv1_scale.x, mat.uv1_scale.y)
		offset = Vector2(mat.uv1_offset.x, mat.uv1_offset.y)
	elif mat is ShaderMaterial:
		var color = mat.get_shader_parameter("tint")
		if color is Color: tint *= color.srgb_to_linear()
		var albedo = mat.get_shader_parameter("albedo_tex")
		if not albedo: albedo = mat.get_shader_parameter("paint_tex")
		if albedo is Texture2D: tex = texture_id(albedo)
		var meters = mat.get_shader_parameter("tile_m")
		if meters is float: tile = meters
	var colors := PackedColorArray()
	colors.resize(n)
	var basis := xf.basis.inverse().transposed()
	for j in n:
		var c := tint
		if vc: c *= a[Mesh.ARRAY_COLOR][j]
		var light := 1.0
		if normals != null:
			var normal: Vector3 = (basis * normals[j]).normalized()
			light = 0.42 + 0.58 * maxf(0, normal.dot(sun))
			if tile > 0.0:
				var p := pos[j] / tile
				match normal.abs().max_axis_index():
					0: uv[j] = Vector2(p.z, p.y)
					1: uv[j] = Vector2(p.x, p.z)
					2: uv[j] = Vector2(p.x, p.y)
		colors[j] = Color(c.r * light, c.g * light, c.b * light, c.a)
		uv[j] = uv[j] * scale + offset
	file.store_32(2)
	file.store_32(tex)
	file.store_32(int(mask))
	file.store_32(n)
	file.store_32(idx.size())
	file.store_buffer(pos.to_byte_array())
	file.store_buffer(uv.to_byte_array())
	file.store_buffer(colors.to_byte_array())
	file.store_buffer(idx.to_byte_array())
	surfaces += 1
	triangles += idx.size() / 3

# Record control layout and strings, not pixels. Both clients construct the UI.
func controls(node: Node, out: FileAccess):
	if node is Control and not node.is_visible_in_tree():
		return
	if node is Label or node is Button or node is PanelContainer:
		var box: Rect2 = node.get_global_rect()
		var bg := Color.TRANSPARENT
		var fg := Color.BLACK
		var fs := 0
		var align := 0
		var label := ""
		if node is PanelContainer or node is Button:
			var style := (node as Control).get_theme_stylebox("panel" if node is PanelContainer else "normal")
			if style is StyleBoxFlat:
				bg = style.bg_color
		if node is Label or node is Button:
			fg = node.get_theme_color("font_color")
			fs = node.get_theme_font_size("font_size")
			label = node.text.replace("\t", " ").replace("\n", "\\n")
			align = node.alignment if node is Button else node.horizontal_alignment
		out.store_line("%d\t%d\t%d\t%d\t%s\t%s\t%d\t%d\t%s" % [
			box.position.x, box.position.y, box.size.x, box.size.y,
			bg.to_html(), fg.to_html(), fs, align, label])
	for child in node.get_children():
		controls(child, out)
