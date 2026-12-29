
# Shared boarding canopy fittings. Coordinates relative to the platform.
func _canopy_fittings(parent: Node, base: Vector3) -> void:
	var iron := mat(Color("294943"), 0.32, 0.44)
	var bronze := mat(Color("cc934c"), 0.32, 0.58)
	var nickel := mat(Color("adb2af"), 0.29, 0.72)
	var porcelain := mat(Color("ffe4ac"), 0.23)
	var dark: Material = MATS["steel_dark"]
	for px in [-12.35, -6.0, 0.0, 6.0, 12.35]:
		var pillar := base + Vector3(px, 0, 8.85)
		# Flared cast shoes, collars and anchor studs
		cylm(parent, pillar + Vector3.UP * 0.22, 0.156, 0.205, 0.22, iron, Vector3.ZERO, 20)
		cylm(parent, pillar + Vector3.UP * 0.45, 0.132, 0.155, 0.32, iron, Vector3.ZERO, 20)
		for h in [0.31, 0.62, 2.91, 3.79]:
			cylm(parent, pillar + Vector3.UP * h, 0.167, 0.167, 0.045, bronze, Vector3.ZERO, 24)
		for side in [-1, 1]:
			for edge in [-1, 1]:
				cylm(parent, pillar + Vector3(side*0.163,0.139,edge*0.163),0.025,0.025,0.04,nickel,Vector3.ZERO,6)
			if absf(px+side*1.18) > 12.6: continue
			# Curved haunch from post to purlin, with triangular web
			var last := pillar + Vector3(0,2.94,0)
			for i in range(1,13):
				var angle := PI * i / 24.0
				var pt := pillar + Vector3(side*1.18*(1.0-cos(angle)),2.94+0.88*sin(angle),0)
				beam(parent,last,pt,0.054,iron,12)
				if i in [4,7,10]:
					beam(parent,pt,Vector3(pt.x,pillar.y+3.84,pt.z),0.022,bronze,12)
				last = pt
		beam(parent,pillar+Vector3(0,2.96,0),pillar+Vector3(0,3.92,-1.5),0.075,iron,16)
	beam(parent,base+Vector3(-12.65,3.84,8.85),base+Vector3(12.65,3.84,8.85),0.09,iron,16)
	# Folded lip of the gutter and the two brass drip edges
	for h in [3.74,3.94]:
		beam(parent,base+Vector3(-12.78,h,9.66),base+Vector3(12.78,h,9.66),0.028,bronze,16)
	boxm(parent,base+Vector3(0,3.84,9.63),Vector3(25.55,0.19,0.09),iron)
	for x in [-10.4,-7.2,-4.0,-0.8,2.4,5.6,8.8,12.0]:
		var p := base+Vector3(x,3.36,5.1)
		cylm(parent,p+Vector3.UP*0.32,0.021,0.021,0.58,dark)
		cylm(parent,p+Vector3.UP*0.095,0.064,0.095,0.13,bronze)
		cylm(parent,p,0.085,0.31,0.128,iron,Vector3.ZERO,32)
		cylm(parent,p-Vector3.UP*0.063,0.312,0.312,0.021,bronze,Vector3.ZERO,32)
		cylm(parent,p-Vector3.UP*0.08,0.278,0.222,0.04,porcelain,Vector3.ZERO,32)
