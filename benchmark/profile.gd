extends Node

var park
var target := OS.get_environment("PARK_CAPTURE")
const STEPS = ["open", "summary", "management", "editor", "back", "next_day"]

func _ready():
	park = load("res://main.tscn").instantiate()
	add_child(park)
	while not park.boot_done:
		await get_tree().process_frame
	park.dyn_warmup = 1e6
	park.save_path = "user://benchmark-only.json"
	park.tutorial_done = true
	park.unlocked_lv = 6
	park.coins = 100000
	for i in 8:
		await get_tree().process_frame
	print("READY ", get_viewport().size, " scale=", get_viewport().scaling_3d_scale)
	for cycle in 3:
		for step in STEPS:
			await get_tree().process_frame
			var start := Time.get_ticks_usec()
			match step:
				"open":
					park.test_done = true
					park._open_park()
				"summary": park._close_day()
				"management": park._to_management()
				"editor":
					park.unlocked_lv = 6
					if not park._editor_open():
						get_tree().quit(2)
						return
				"back": park._editor_close(false)
				"next_day": park._next_day()
			var cpu := Time.get_ticks_usec() - start
			if target == step:
				for frame in 5:
					await get_tree().process_frame
				load("res://capture.gd").new().capture(park, OS.get_environment("PARK_FILE"))
				get_tree().quit()
				return
			if not target.is_empty():
				continue
			var times := []
			for frame in 5:
				await get_tree().process_frame
				var now := Time.get_ticks_usec()
				times.append(now - start)
				start = now
			print("STEP ", cycle, " ", step, " ", cpu, " ", times)
	get_tree().quit()
