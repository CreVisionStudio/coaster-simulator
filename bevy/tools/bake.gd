extends Node
func _ready():
	var initial := Node.get_orphan_node_ids()
	var park = load("res://main.tscn").instantiate()
	add_child(park)
	while not park.boot_done: await get_tree().process_frame
	save_sound(park, OS.get_environment("BAKE_DIR"))
	load("res://export.gd").new().bake(park, OS.get_environment("BAKE_DIR"))
	# Only release empty, unattached helper nodes created by the disposable scene.
	park.free()
	for id in Node.get_orphan_node_ids():
		if id in initial: continue
		var node := instance_from_id(id)
		if node is Node3D and node.name == &"" and node.get_parent() == null and node.get_child_count() == 0:
			node.free()
	get_tree().quit()

func save_sound(park, dest):
	var folder: String = dest + "/sound"
	DirAccess.make_dir_recursive_absolute(folder)
	for bank in [park.sfx_streams, park.loop_streams]:
		for id in bank:
			assert(bank[id].save_to_wav(folder + "/" + id + ".wav") == OK)
	for idx in park.bgm_specs.size():
		var job: Dictionary = park._bgm_job_begin(idx)
		while not park._bgm_job_step(job, Time.get_ticks_usec() + 1000000):
			pass
		var wave := AudioStreamWAV.new()
		wave.format = AudioStreamWAV.FORMAT_16_BITS
		wave.mix_rate = park.BGM_RATE
		wave.data = job.data
		assert(wave.save_to_wav(folder + "/bgm%d.wav" % idx) == OK)
	print("SOUND READY")
