extends Node3D

var materials := {}
var textures := [null]
var source: FileAccess
var count := 0

func material(id: int, mask: int) -> StandardMaterial3D:
	var key := Vector2i(id, mask)
	if not materials.has(key):
		var m := StandardMaterial3D.new()
		m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		m.vertex_color_use_as_albedo = true
		m.cull_mode = BaseMaterial3D.CULL_DISABLED
		m.albedo_texture = textures[id]
		m.texture_filter = BaseMaterial3D.TEXTURE_FILTER_LINEAR
		if mask:
			m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA_SCISSOR
			m.alpha_scissor_threshold = 0.5
		materials[key] = m
	return materials[key]

func read_surface():
	var mat := material(source.get_32(), source.get_32())
	var n := source.get_32()
	var k := source.get_32()
	var a := []
	a.resize(Mesh.ARRAY_MAX)
	a[Mesh.ARRAY_VERTEX] = source.get_buffer(12 * n).to_vector3_array()
	a[Mesh.ARRAY_TEX_UV] = source.get_buffer(8 * n).to_vector2_array()
	a[Mesh.ARRAY_COLOR] = source.get_buffer(16 * n).to_color_array()
	a[Mesh.ARRAY_INDEX] = source.get_buffer(4 * k).to_int32_array()
	var node := MeshInstance3D.new()
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a)
	node.mesh = mesh
	node.material_override = mat
	add_child(node)
	count += 1

func _ready():
	source = FileAccess.open(OS.get_environment("PARK_FILE"), FileAccess.READ)
	if not source or source.get_32() != 0x314b5250:
		get_tree().quit(2)
		return
	var view := source.get_buffer(36).to_vector3_array()
	var camera := Camera3D.new()
	add_child(camera)
	camera.look_at_from_position(view[0], view[0] + view[1], view[2])
	camera.fov = rad_to_deg(source.get_float())
	camera.near = source.get_float()
	camera.far = source.get_float()
	RenderingServer.set_default_clear_color(Color("88badd"))
	while true:
		match source.get_32():
			0: break
			1:
				var w := source.get_32()
				var h := source.get_32()
				var img := Image.create_from_data(w, h, false, Image.FORMAT_RGBA8, source.get_buffer(w*h*4))
				textures.append(ImageTexture.create_from_image(img))
			2: read_surface()
			_:
				get_tree().quit(3)
				return
	if count == 0 or source.get_position() != source.get_length():
		get_tree().quit(4)
		return
	source.close()
	add_child(layer)
	layout = FileAccess.get_file_as_string(OS.get_environment("PARK_FILE") + ".tsv").split("\n", false)
	if layout.is_empty() or face.load_dynamic_font(OS.get_environment("PARK_FONT")) != OK:
		get_tree().quit(6)
		return
	rebuild_panel()
	print("SURFACES ", count)
	var previous := 0
	var frames := []
	var n := int(OS.get_environment("PARK_FRAMES"))
	for i in range(n + 11):
		if i > 10 and (i - 11) % 20 == 0: rebuild_panel()
		await RenderingServer.frame_post_draw
		var now := Time.get_ticks_usec()
		if i > 10: frames.append(now - previous)
		previous = now
	print("FRAMES ", JSON.stringify(frames))
	var out := OS.get_environment("PARK_SHOT")
	if not out.is_empty():
		if get_viewport().get_texture().get_image().save_png(out) != OK:
			get_tree().quit(5)
			return
	get_tree().quit()

var layer := CanvasLayer.new()
var layout: PackedStringArray
var face := FontFile.new()

func rebuild_panel():
	for old in layer.get_children():
		layer.remove_child(old)
		old.queue_free()
	for line in layout:
		var row := line.split("\t", true, 8)
		var box := ColorRect.new()
		box.position = Vector2(float(row[0]), float(row[1]))
		box.size = Vector2(float(row[2]), float(row[3]))
		box.color = Color(row[4])
		box.clip_contents = true
		layer.add_child(box)
		if not row[8].is_empty():
			var label := Label.new()
			label.add_theme_font_override("font", face)
			label.add_theme_font_size_override("font_size", int(row[6]))
			label.add_theme_color_override("font_color", Color(row[5]))
			label.text = row[8].replace("\\n", "\n")
			label.size = box.size
			label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			label.horizontal_alignment = int(row[7]) as HorizontalAlignment
			label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
			box.add_child(label)
