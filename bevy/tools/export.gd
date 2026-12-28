extends "res://capture.gd"

var groups := {}
var metadata: FileAccess

func bake(park, dest):
	camera = park.camera
	metadata = FileAccess.open(dest + "/parts.txt", FileAccess.WRITE)
	for i in park.cars.size():
		register(park.cars[i], "car", i, 0)
	for b in park.bars:
		register(b.pivot, "bar", b.car * 2 + b.seat, 0)
	for g in park.gate_pivots:
		register(g.pivot, "gate", int(g.pivot.is_visible_in_tree() == false), g.sign)
	for config in park.gate_config_roots:
		register(config[0], "layout", int(config[1]), 0)
		config[0].visible = true
	for lane in park.gate_lane_roots:
		if lane[1] == 0 or lane[1] == 5:
			register(lane[0], "layout", 1, 0)
			lane[0].visible = true
	for car in park.cars: car.visible = true
	if park.motor_node:
		register(park.motor_node, "motor", 0, 0)
		park.motor_node.visible = true
	for kind in park.panel_buttons:
		var p: Vector3 = park.panel_buttons[kind].pos
		metadata.store_line("button %s %f %f %f" % [kind,p.x,p.y,p.z])
	metadata.close()
	file = FileAccess.open(dest + "/scene.raw",FileAccess.WRITE)
	park.track_root.visible = false
	if park.ruins_root: groups[park.ruins_root] = 90
	visit(park)
	park.track_root.visible = true
	# Use the original rigid standing/seated rigs until skin animation is ported.
	park.char_mode = "procedural"
	for i in 6:
		var guest = park._obtain_guest()
		guest.phase = "queue"
		guest.node.visible = true
		for sitting in 2:
			part = 100 + i * 2 + sitting
			guest.stand.visible = sitting == 0
			guest.sit.visible = sitting == 1
			visit(guest.node)
	file.store_32(0)
	file.close()
	part = 0
	for level in range(1, 6):
		if level > 1:
			park.c_lv[0] = level
			park.c_material[0] = park._prefab_material(level)
			park._build_track_curve()
			park._build_track_mesh()
		save_track(park, dest, level)
	save_temple(park, dest)
	save_decor(park, dest)
	print("BAKED ", surfaces, " surfaces ", triangles, " triangles")

func register(node, kind, slot, direction):
	var id := groups.size()+1
	groups[node] = id
	var p: Vector3 = node.global_position
	metadata.store_line("%s %d %d %d %f %f %f" % [kind,id,slot,direction,p.x,p.y,p.z])

func visit(node):
	var previous := part
	if groups.has(node): part = groups[node]
	super.visit(node)
	part = previous


func save_track(park, dest, level):
	metadata = FileAccess.open(dest + "/track%d.txt" % level, FileAccess.WRITE)
	var length: float = park.track_length
	var frames = park.track_frames[0]
	var spans := FileAccess.open(dest + "/speed%d.txt" % level, FileAccess.WRITE)
	for kind in ["launch_spans","inversion_spans","splash_spans"]:
		for span in frames[kind]:
			spans.store_line("%s %f %f %f" % [kind, fposmod(span.s0-park.station_s,length), fposmod(span.s1-park.station_s,length), span.get("speed",14.0)])
	spans.close()
	metadata.store_line("%f %f %f %f" % [length, fposmod(park.lift_start_s-park.station_s,length), fposmod(park.lift_top_s-park.station_s,length), camera.fov])
	for i in 2048:
		var frame = park._frame_at(0, park.station_s + length * i/2048.0)
		var p: Vector3 = frame.pos
		var q: Quaternion = frame.basis.get_rotation_quaternion()
		metadata.store_line("%.7f %.7f %.7f %.7f %.7f %.7f %.7f" % [p.x,p.y,p.z,q.x,q.y,q.z,q.w])
	metadata.close()
	textures.clear()
	file = FileAccess.open(dest + "/scene%d.raw" % level, FileAccess.WRITE)
	visit(park.track_root)
	file.store_32(0)
	file.close()

func save_temple(park, dest):
	park.c_lv[1] = 1
	park._build_c2()
	park._reset_c2()
	textures.clear()
	groups.clear()
	metadata = FileAccess.open(dest + "/temple.txt", FileAccess.WRITE)
	for i in 4:
		register(park.c2_cars[i], "car", i, 0)
	for b in park.c2_bars:
		if b.car < 4: register(b.pivot, "bar", b.car*2+b.seat, 0)
	for g in park.c2_gate_pivots:
		register(g.pivot, "gate", 0, g.sign)
	metadata.close()
	file = FileAccess.open(dest + "/scene6.raw", FileAccess.WRITE)
	if park.c2_ruins_root: groups[park.c2_ruins_root] = 91
	visit(park.c2_root)
	for i in 4: visit(park.c2_cars[i])
	file.store_32(0)
	file.close()

func save_decor(park, dest):
	textures.clear()
	groups.clear()
	file = FileAccess.open(dest + "/scene7.raw", FileAccess.WRITE)
	var defs = park._decor_defs()
	for i in defs.size():
		for variant in 2:
			part = i * 3 + variant
			var prop = park._build_decor_node(defs[i].id, -1 if variant == 0 else 0)
			park.add_child(prop)
			visit(prop)
			prop.free()
	for slot in 2:
		for theme in range(1, 7):
			part = defs.size() * 3 + slot * 6 + theme - 1
			park.c_theme[slot] = park.THEME_DEFS[theme].id
			park._rebuild_theme_overlay(slot)
			visit(park.theme_roots[slot])
	file.store_32(0)
	file.close()
	part = 0
