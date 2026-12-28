extends Node
func _ready():
	var park = load("res://main.tscn").instantiate()
	add_child(park)
	while not park.boot_done: await get_tree().process_frame
	load("res://export.gd").new().bake(park, OS.get_environment("BAKE_DIR"))
	get_tree().quit()
