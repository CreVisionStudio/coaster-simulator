extends Node
func _ready():
	var initial := Node.get_orphan_node_ids()
	var park = load("res://main.tscn").instantiate()
	add_child(park)
	while not park.boot_done: await get_tree().process_frame
	load("res://export.gd").new().bake(park, OS.get_environment("BAKE_DIR"))
	# Only release empty, unattached helper nodes created by the disposable scene.
	park.free()
	for id in Node.get_orphan_node_ids():
		if id in initial: continue
		var node := instance_from_id(id)
		if node is Node3D and node.name == &"" and node.get_parent() == null and node.get_child_count() == 0:
			node.free()
	get_tree().quit()
