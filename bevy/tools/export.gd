extends "res://capture.gd"

var groups := {}
var metadata: FileAccess

func bake(park, dest):
	camera = park.camera
	metadata = FileAccess.open(dest + "/track.txt", FileAccess.WRITE)
	var length: float = park.track_length
	metadata.store_line("%f %f %f %f" % [length, fposmod(park.lift_start_s-park.station_s,length), fposmod(park.lift_top_s-park.station_s,length), camera.fov])
	for i in 2048:
		var frame = park._frame_at(0, park.station_s + length * i/2048.0)
		var p: Vector3 = frame.pos
		var q: Quaternion = frame.basis.get_rotation_quaternion()
		metadata.store_line("%.7f %.7f %.7f %.7f %.7f %.7f %.7f" % [p.x,p.y,p.z,q.x,q.y,q.z,q.w])
	metadata.close()
	metadata = FileAccess.open(dest + "/parts.txt", FileAccess.WRITE)
	for i in park.cars.size():
		register(park.cars[i], "car", i, 0)
	for b in park.bars:
		register(b.pivot, "bar", b.car * 2 + b.seat, 0)
	for g in park.gate_pivots:
		register(g.pivot, "gate", g.side, g.sign)
	for kind in park.panel_buttons:
		var p: Vector3 = park.panel_buttons[kind].pos
		metadata.store_line("button %s %f %f %f" % [kind,p.x,p.y,p.z])
	metadata.close()
	file = FileAccess.open(dest + "/scene.raw",FileAccess.WRITE)
	visit(park)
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
