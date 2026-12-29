
# Radiused edges for solid panels. Keep the broad faces planar, put the
# edge rings only at the corners, and keep the original box dimensions.
func _edge_mesh(size: Vector3, material: Material) -> ArrayMesh:
	var half := size * 0.5
	var rad := minf(0.026, minf(half.x, minf(half.y, half.z)) * 0.44)
	var inner := half - Vector3.ONE * rad
	var points := PackedVector3Array()
	var normals := PackedVector3Array()
	var coords := PackedVector2Array()
	var indices := PackedInt32Array()
	for axis in 3:
		var u := (axis+1)%3
		var v := (axis+2)%3
		for side in [-1.0,1.0]:
			var start := points.size()
			for y in [-half[v],-inner[v],inner[v],half[v]]:
				for x in [-half[u],-inner[u],inner[u],half[u]]:
					var p := Vector3.ZERO
					p[axis] = half[axis]*side
					p[u] = x*side
					p[v] = y
					var core := p.clamp(-inner, inner)
					var n := (p-core).normalized()
					points.append(core + n*rad)
					normals.append(n)
					coords.append(Vector2(x/size[u]+0.5,0.5-y/size[v]))
			for j in 3:
				for k in 3:
					var a := start+j*4+k
					indices.append_array([a,a+4,a+1,a+1,a+4,a+5])
	var data := []
	data.resize(Mesh.ARRAY_MAX)
	data[Mesh.ARRAY_VERTEX] = points
	data[Mesh.ARRAY_NORMAL] = normals
	data[Mesh.ARRAY_TEX_UV] = coords
	data[Mesh.ARRAY_INDEX] = indices
	var result := ArrayMesh.new()
	result.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES,data)
	result.surface_set_material(0,material)
	return result

func _finish_solids(node: Node) -> void:
	if node is MeshInstance3D:
		var mesh: Mesh = node.mesh
		if mesh is BoxMesh and mesh.size[mesh.size.min_axis_index()] > 0.012:
			node.mesh = _edge_mesh(mesh.size,mesh.material)
		elif mesh is CylinderMesh and mesh.radial_segments >= 8 and maxf(mesh.top_radius,mesh.bottom_radius) >= 0.045:
			mesh.radial_segments = maxi(mesh.radial_segments, 28)
		elif mesh is SphereMesh and mesh.radius > 0.18:
			mesh.radial_segments = 32
			mesh.rings = 18
	for child in node.get_children():
		_finish_solids(child)

func _band(p: Node, at: Vector3, r: float, w: float, m: Material, rot := Vector3.ZERO) -> void:
	_torus_at(p,at,r-w,r+w,m,rot)

func _stud(p: Node, at: Vector3, r: float, m: Material) -> void:
	cylm(p,at,r,r,0.016,m,Vector3(PI/2,0,0),6)

func _blossom(p: Node, at: Vector3, r: float, m: Material) -> void:
	for i in 6:
		var a := i*TAU/6.0
		var petal := spherem(p,at+Vector3(cos(a),sin(a),0)*r*0.67,r,m,Vector3(0.68,0.32,0.20))
		petal.rotation.z = a
		petal.mesh.radial_segments = 10
		petal.mesh.rings = 5
	_stud(p,at+Vector3.BACK*r*0.23,r*0.29,MATS["yellow"])

func _finish_prop(p: Node3D, id: String, accent: Material) -> void:
	var iron := mat(Color("26343b"),0.36,0.56)
	var brass := mat(Color("daad63"),0.28,0.66)
	var oak: Material = MATS["wood"]
	var dark: Material = MATS["wood_dark"]
	var rope: Material = MATS["rope"]
	var rock: Material = MATS["stone_dark"]
	var face := Vector3(PI/2,0,0)
	var across := Vector3(0,0,PI/2)
	match id:
		"statue":
			for s in [-1,1]:
				_band(p,Vector3(s*0.293,2.29,0.09),0.084,0.019,brass,face)
				boxm(p,Vector3(s*0.127,2.485,0.27),Vector3(0.245,0.058,0.09),rock).rotation.z=s*0.17
				for h in 3:
					boxm(p,Vector3(s*0.28,0.78+h*0.19,0.306),Vector3(0.14,0.13,0.06),rock,Vector3(0,0,PI/4))
			boxm(p,Vector3(0,2.287,0.29),Vector3(0.095,0.17,0.125),MATS["stone"])
			for y in [0.09,0.52]:
				boxm(p,Vector3.UP*y,Vector3(1.15,0.09,1.15),MATS["stone"])
		"torch":
			var amber := mat(Color("ff951c"),0.32)
			for child in p.get_children():
				if child is MeshInstance3D and child.mesh is SphereMesh and child.position.y > 1.6:
					child.mesh.material = amber
			for i in 7:
				_band(p,Vector3.UP*(1.09+i*0.03),0.07,0.016,rope)
			for i in 8:
				var d := Vector3(cos(i*PI/4),0,sin(i*PI/4))
				beam(p,d*0.085+Vector3.UP*1.44,d*0.165+Vector3.UP*1.76,0.018,iron)
			_band(p,Vector3.UP*1.69,0.164,0.018,brass)
			cylm(p,Vector3(0.045,2.09,0),0.003,0.096,0.32,amber,Vector3(0,0,-0.28))
		"flag":
			for h in [2.67,3.23]:
				_band(p,Vector3.UP*h,0.055,0.013,brass)
			beam(p,Vector3(0,0.65,0.06),Vector3(0,3.38,0.06),0.009,rope)
			for emblem in p.get_children():
				if emblem is MeshInstance3D and emblem.mesh is BoxMesh and emblem.mesh.size.x < 0.4:
					emblem.free()
			for part in p.get_children():
				if part is MeshInstance3D and part.mesh is BoxMesh and part.mesh.size.x > 1.0:
					var cloth: Material = part.mesh.material
					part.free()
					for i in 20:
						var x := (i+0.5)/20.0
						var z := 0.067*sin(x*TAU*1.4)-0.12*x
						var tilt: float = -atan(0.067*TAU*1.4*cos(x*TAU*1.4)-0.12)
						boxm(p,Vector3(0.025+x*1.05,2.95-0.055*x*x,z),Vector3(0.055/cos(tilt),0.62,0.012),cloth,Vector3(0,tilt,0))
						var diamond := 0.41-absf(x-0.5)*2.1
						if diamond>0:
							boxm(p,Vector3(0.025+x*1.05,2.95-0.055*x*x,z+0.012),Vector3(0.055/cos(tilt),diamond,0.008),brass,Vector3(0,tilt,0))
					break
		"plant":
			for h in [0.08,0.47,0.55]:
				_band(p,Vector3.UP*h,0.48+h*0.25,0.028,brass)
			for j in 6:
				var a := j*TAU/6.0+0.4
				_blossom(p,Vector3(cos(a)*0.57,1.05,sin(a)*0.57+0.044),0.11,MATS["cream"])
		"bench":
			for x in [-1.0,1.0]:
				beam(p,Vector3(x,0.42,0.23),Vector3(x,1.09,0.38),0.033,iron)
				beam(p,Vector3(x,0.45,-0.22),Vector3(x,0.74,-0.22),0.029,iron)
				beam(p,Vector3(x,0.74,-0.22),Vector3(x,0.74,0.30),0.041,dark)
				for y in [0.78,1.02]:
					_stud(p,Vector3(x,y,0.33+(y-0.78)*0.21),0.024,brass)
		"sign":
			for s in [-1,1]:
				for y in [1.29,1.81]:
					_stud(p,Vector3(s*0.74,y,0.099),0.035,brass)
				beam(p,Vector3(s*0.55,0.82,0),Vector3(s*0.24,1.22,0),0.043,dark)
		"lantern":
			for x in [-0.128,0.128]:
				for z in [-0.128,0.128]:
					beam(p,Vector3(x,2.26,z),Vector3(x,2.65,z),0.014,iron)
			for h in [2.36,2.54]:
				boxm(p,Vector3(0,h,0),Vector3(0.268,0.019,0.268),brass)
			cylm(p,Vector3.UP*2.84,0.03,0.28,0.17,iron,Vector3(0,PI/4,0),4)
			spherem(p,Vector3.UP*2.96,0.05,brass)
		"fountain":
			var pool := mat(Color("388f99"),0.14,0.19)
			var spray := mat(Color("b8eeed"),0.16,0.13)
			for child in p.get_children():
				if child is MeshInstance3D and child.mesh is CylinderMesh and child.mesh.height>1.5:
					child.free()
			cylm(p,Vector3.UP*0.796,1.4,1.4,0.01,pool,Vector3.ZERO,52)
			for y in [0.12,0.65,0.78]:
				_band(p,Vector3.UP*y,1.68-0.18*y,0.059,rock)
			for i in 6:
				var last := Vector3.UP*1.95
				for j in range(1,13):
					var t := j/12.0
					var pt := Vector3(cos(i*PI/3)*1.21*t,1.95+1.5*t-2.65*t*t,sin(i*PI/3)*1.21*t)
					beam(p,last,pt,0.024,spray,8)
					last=pt
				_band(p,last,0.11,0.009,spray)
		"crate":
			for x in [-0.34,0.34]:
				for y in [0.08,0.71]:
					boxm(p,Vector3(x,y,0.431),Vector3(0.11,0.11,0.02),iron)
					_stud(p,Vector3(x,y,0.449),0.022,brass)
		"barrel":
			for y in [0.04,0.80]:
				_band(p,Vector3.UP*y,0.345-y*0.047,0.019,iron)
			for i in 16:
				var d := Vector3(cos(i*PI/8),0,sin(i*PI/8))
				beam(p,d*0.34,d*0.30+Vector3.UP*0.84,0.006,dark,6)
			cylm(p,Vector3(0.135,0.85,0),0.042,0.046,0.03,dark)
		"streetlamp":
			for h in [0.3,0.39,2.46,2.64]:
				_band(p,Vector3.UP*h,0.076,0.017,brass)
			beam(p,Vector3.UP*2.38,Vector3(0.415,2.785,0),0.019,iron)
			_band(p,Vector3(0.62,2.79,0),0.224,0.014,brass)
		"flowerbed":
			for child in p.get_children():
				if child is MeshInstance3D and child.mesh is SphereMesh and child.position.y > 0.7:
					child.free()
			for i in 7:
				_blossom(p,Vector3(-0.66+i*0.22,0.778,0.22 if i%2==0 else -0.22),0.088,accent if i%2==0 else MATS["cream"])
			for x in [-0.78,0.78]:
				boxm(p,Vector3(x,0.26,0.505),Vector3(0.065,0.46,0.035),iron)
				_stud(p,Vector3(x,0.39,0.53),0.018,brass)
		"rock":
			for i in 7:
				var a := i*TAU/7.0
				var chip := spherem(p,Vector3(0.58*cos(a),0.14,0.48*sin(a)),0.18,MATS["rock"],Vector3(1.25,0.86,0.76))
				chip.rotation=Vector3(a*0.37,a,a*0.2)
		"stump":
			for r in [0.065,0.14,0.22,0.315,0.389]:
				_band(p,Vector3.UP*(0.715 if r<0.26 else 0.685),r,0.005,dark)
			for i in 7:
				var d := Vector3(cos(i*TAU/7),0,sin(i*TAU/7))
				beam(p,d*0.39+Vector3.UP*0.48,d*0.68+Vector3.UP*0.04,0.10,MATS["bark"])
		"guidepost":
			for s in [-1,1]:
				var board := Node3D.new()
				p.add_child(board)
				board.position=Vector3(0.42 if s>0 else -0.4,1.48 if s>0 else 1.14,0)
				board.rotation.y=0.15 if s>0 else -0.35
				_stud(board,Vector3(-s*0.38,0,0.037),0.029,iron)
				for h in [-1,1]:
					beam(board,Vector3(s*0.23,h*0.079,0.041),Vector3(s*0.37,0,0.041),0.016,MATS["cream"])
		"arch":
			for x in [-1.05,1.05]:
				beam(p,Vector3(x,2.04,0),Vector3(x*0.59,2.46,0),0.047,oak)
				for h in [2.15,2.21,2.32]:
					_band(p,Vector3(x,h,0),0.083,0.018,rope)
		"fence":
			for x in [-1.05,-0.35,0.35,1.05]:
				for h in [0.38,0.78]:
					_stud(p,Vector3(x,h,0.062),0.023,brass)
				boxm(p,Vector3(x,0.085,0),Vector3(0.14,0.17,0.14),iron)
		"parasol":
			for i in 12:
				var d := Vector3(cos(i*PI/6),0,sin(i*PI/6))
				beam(p,Vector3.UP*2.494,d*1.25+Vector3.UP*2.07,0.013,MATS["cream"])
				beam(p,Vector3.UP*1.89,d*0.63+Vector3.UP*2.24,0.013,oak)
				spherem(p,d*1.25+Vector3.UP*2.067,0.027,brass)
		"topiary":
			for y in [0.1,0.5,0.6]:
				_band(p,Vector3.UP*y,0.41+y*0.20,0.027,brass)
			for i in 12:
				var a := i*PI/6
				spherem(p,Vector3(0.31*cos(a),0.67,0.31*sin(a)),0.149,MATS["foliage2"],Vector3(1,0.72,1))
		"well":
			for i in 18:
				var a := i*TAU/18.0
				boxm(p,Vector3(sin(a)*0.75,0.95,cos(a)*0.75),Vector3(0.253,0.136,0.23),rock,Vector3(0,a,0))
			for j in 10:
				_band(p,Vector3((j-4.5)*0.031,1.95,0),0.076,0.016,rope,across)
			beam(p,Vector3(0.92,1.95,0),Vector3(0.92,1.68,0),0.027,iron)
			beam(p,Vector3(0.92,1.95,0),Vector3(0.72,1.95,0),0.033,iron)
			beam(p,Vector3(0.92,1.68,0),Vector3(1.11,1.68,0),0.034,oak)
		"cart":
			for z in [-0.678,0.678]:
				_band(p,Vector3(-0.45,0.48,z),0.447,0.03,iron,face)
				for i in 10:
					var a := i*TAU/10
					beam(p,Vector3(-0.45,0.48,z),Vector3(-0.45+cos(a)*0.43,0.48+sin(a)*0.43,z),0.022,oak)
		"balloons":
			for i in 5:
				var a := i*TAU/5.0
				var knot := Vector3(0.34*cos(a),1.695+0.16*(i%2),0.34*sin(a))
				cylm(p,knot,0.012,0.04,0.055,accent)
				beam(p,knot,knot+Vector3(0.04,-0.16,0.045),0.008,accent)
			_band(p,Vector3.UP*1.48,0.055,0.02,brass)
		"anchor":
			for link in p.get_child(0).get_children():
				if link is MeshInstance3D and link.mesh is TorusMesh:
					link.rotation.x=PI/2
			for i in 6:
				_band(p,Vector3.UP*(0.81+i*0.054),0.075,0.027,rope)
			for x in [-0.4,0.4]:
				_band(p,Vector3(x,1.50,0),0.055,0.016,brass,across)
		"ship_wheel":
			for wheel in p.get_child(0).get_children():
				if wheel is MeshInstance3D and wheel.mesh is TorusMesh:
					wheel.rotation.x=PI/2
			for r in [0.61,0.704]:
				_band(p,Vector3(0,1.2075,0.028),r,0.012,brass,face)
			for i in 8:
				var a := i*PI/4
				_stud(p,Vector3(cos(a)*0.655,1.2075+sin(a)*0.655,0.064),0.025,brass)
			_stud(p,Vector3(0,1.2075,0.095),0.08,iron)
		"treasure_chest":
			for s in [-1,1]:
				for y in [0.075,0.55]:
					boxm(p,Vector3(s*0.555,y,0.425),Vector3(0.135,0.11,0.042),brass)
					_stud(p,Vector3(s*0.556,y,0.453),0.02,iron)
				_band(p,Vector3(s*0.631,0.46,0),0.114,0.017,brass,across)
			_stud(p,Vector3(0,0.58,0.615),0.027,iron)
			boxm(p,Vector3(0,0.54,0.611),Vector3(0.028,0.073,0.015),iron)
		"cannon":
			var angle := Vector3(0,0,PI/2-0.16)
			for x in [-0.61,-0.49,0.04,0.78]:
				_band(p,Vector3(x,0.92+(x-0.18)*0.161,0),0.205+(x-0.18)*0.038,0.016,brass,angle)
			cylm(p,Vector3(1.105,1.07,0),0.139,0.139,0.028,MATS["black"],angle,32)
			for x in [-0.55,0.38]:
				var r := 0.34 if x<0 else 0.26
				_band(p,Vector3(x,r,0.54),r-0.021,0.025,iron,face)
				_stud(p,Vector3(x,r,0.55),0.072,brass)
		"pirate_mast":
			for s in [-1,1]:
				var tip:=Vector3(0.95*s,3.59,0)
				beam(p,Vector3.UP*4.4,tip,0.014,rope)
				beam(p,tip,Vector3(0.085*s,0.47,-0.23),0.016,rope)
				for i in 4:
					_band(p,Vector3(s*(0.67+0.057*i),3.59,0),0.056,0.018,rope,across)
		"rum_barrels":
			for origin in [Vector3(-0.36,0,0),Vector3(0.36,0,0.1),Vector3(0,0.84,0.05)]:
				for y in [0.04,0.80]:
					_band(p,origin+Vector3.UP*y,0.34-y*0.048,0.016,iron)
				for i in 14:
					var d := Vector3(cos(i*TAU/14),0,sin(i*TAU/14))
					beam(p,origin+d*0.34,origin+d*0.30+Vector3.UP*0.84,0.006,dark,6)
				_stud(p,origin+Vector3(0,0.42,0.325),0.069,brass)
		"snowman":
			for s in [-1,1]:
				var hand := Vector3(0.779*s,1.539,0.0475)
				beam(p,hand,hand+Vector3(0.066*s,0.085,0.01),0.017,dark)
				beam(p,hand-Vector3(0.11*s,0.06,0),hand+Vector3(0,0.12,0),0.016,dark)
			for i in 5:
				var x := (i-2)*0.048
				spherem(p,Vector3(x,1.593+x*x*3.3,0.239),0.016,iron)
			_band(p,Vector3.UP*1.956,0.194,0.026,accent)
		"snow_pine":
			for level in 3:
				var y := 0.5+0.744*level
				var r := 0.91-0.217*level
				for i in 11:
					var angle := TAU*i/11+level*0.41
					var twig := spherem(p,Vector3(cos(angle)*r*0.78,y+0.115,sin(angle)*r*0.78),r,MATS["conifer"],Vector3(0.34,0.125,0.175))
					twig.rotation=Vector3(0,-angle,-0.49)
					twig.mesh.radial_segments=12
					twig.mesh.rings=6
					if i%2==0:
						var snow := spherem(p,twig.position+Vector3.UP*(0.087*r),r*0.17,MATS["white_paint"],Vector3(1.62,0.54,0.89))
						snow.rotation=twig.rotation
		"sled":
			for s in [-1,1]:
				var z: float = 0.357*s
				beam(p,Vector3(-0.8,0.061,z),Vector3(0.79,0.061,z),0.018,iron)
				beam(p,Vector3(0.99,0.332,z),Vector3(0.819,0.399,z*0.88),0.016,rope)
				for x in [-0.65,-0.32,0.0,0.32,0.65]:
					cylm(p,Vector3(x,0.53,z),0.017,0.017,0.016,brass,Vector3.ZERO,6)
		"firewood":
			for row in 3:
				for i in 4-row:
					var c := Vector3((i-(3-row)*0.5)*0.30,0.16+row*0.27,0.456)
					for radius in [0.044,0.088]:
						_band(p,c,radius,0.004,dark,face)
		"ice_lantern":
			for y in [0.27,1.315]:
				_band(p,Vector3.UP*y,0.401-y*0.075,0.021,brass)
			for i in 10:
				var axis := Vector3(cos(i*PI/5),0,sin(i*PI/5))
				beam(p,axis*0.383+Vector3.UP*0.28,axis*0.31+Vector3.UP*1.32,0.014,MATS["white_paint"])
		"ski_rack":
			for pair in p.get_children():
				if pair is MeshInstance3D: continue
				for ski in pair.get_children():
					if ski is MeshInstance3D and ski.mesh is BoxMesh and ski.position.y>1.7:
						ski.position=Vector3(ski.position.x,1.82,-0.003)
						ski.rotation.x=0.65
			for base in [-0.28,0.34]:
				for dx in [-0.1472,0.1472]:
					for y in [0.52,0.81]:
						boxm(p,Vector3(base+dx,y,0.075-(y-0.78)*0.1),Vector3(0.095,0.082,0.067),iron)
						_stud(p,Vector3(base+dx,y,0.116-(y-0.78)*0.1),0.017,brass)
		"holo_sign":
			for glyph in p.get_children():
				if glyph is MeshInstance3D and glyph.mesh is TorusMesh:
					glyph.rotation.x=PI/2
			for x in [-0.68,0.68]:
				boxm(p,Vector3(x,1.95,0),Vector3(0.052,0.89,0.09),iron)
				for i in 4:
					_stud(p,Vector3(x,1.69+i*0.17,0.047),0.015,brass)
			for i in 7:
				boxm(p,Vector3(-0.475,1.71+i*0.076,0.036),Vector3(0.17-0.01*i,0.012,0.01),accent)
		"robot":
			for x in [-0.112,0.112]:
				_band(p,Vector3(x,1.554,0.372),0.076,0.012,iron,face)
				spherem(p,Vector3(x+0.012,1.578,0.42),0.014,MATS["white_paint"])
			for i in 6:
				boxm(p,Vector3(0,0.49+0.029*i,0.392),Vector3(0.23,0.014,0.024),iron)
		"rocket_model":
			_band(p,Vector3(0,1.55,0.394),0.146,0.021,iron,face)
			for i in 10:
				_stud(p,Vector3(cos(i*PI/5)*0.15,1.55+sin(i*PI/5)*0.15,0.418),0.011,brass)
			for y in [0.89,2.106]:
				_band(p,Vector3.UP*y,0.421-y*0.036,0.014,iron)
		"neon_pylon":
			for y in [0.34,1.04,1.68,2.39]:
				boxm(p,Vector3.UP*y,Vector3(0.305,0.042,0.305),iron)
			for s in [-1,1]:
				beam(p,Vector3(0,0.28,0.28*s),Vector3(0,0.62,0.12*s),0.029,brass)
		"charge_pod":
			for y in [0.24,1.18]:
				_band(p,Vector3.UP*y,0.512-y*0.08,0.021,iron)
			for i in 5:
				boxm(p,Vector3(0,0.597+i*0.067,0.48),Vector3(0.226,0.035,0.012),accent if i<3 else iron)
		"satellite":
			for i in 3:
				var angle := TAU*i/3.0
				var end := Vector3(0,1.72,0.22)+Vector3(cos(angle)*0.65,sin(angle)*0.52,-sin(angle)*0.39)
				beam(p,end,Vector3(0,2.08,0.65),0.016,iron)
			_band(p,Vector3.UP*0.31,0.146,0.027,brass)
		"stone_lantern":
			for z in [-0.245,0.245]:
				for x in [-0.088,0.0,0.088]:
					boxm(p,Vector3(x,1.42,z),Vector3(0.024,0.32,0.025),rock)
				boxm(p,Vector3(0,1.42,z),Vector3(0.29,0.025,0.025),rock)
			for h in [0.27,0.97]:
				_band(p,Vector3.UP*h,0.166,0.034,rock)
		"torii":
			for x in [-0.8925,0.8925]:
				for y in [0.25,0.34,2.405]:
					_band(p,Vector3(x,y,0),0.144,0.023,iron)
			boxm(p,Vector3(0,2.37,0.139),Vector3(0.328,0.422,0.036),brass)
			boxm(p,Vector3(0,2.37,0.166),Vector3(0.275,0.37,0.035),iron)
			boxm(p,Vector3(0,2.37,0.19),Vector3(0.124,0.124,0.02),brass,Vector3(0,0,PI/4))
		"taiko":
			for s in [-1,1]:
				_band(p,Vector3(0,1.071,0.282*s),0.506,0.022,dark,face)
			for i in 24:
				var a := i*TAU/24.0
				var b := (i+1)*TAU/24.0
				var z := 0.23 if i%2==0 else -0.23
				beam(p,Vector3(cos(a)*0.6,1.071+sin(a)*0.6,z),Vector3(cos(b)*0.6,1.071+sin(b)*0.6,-z),0.012,rope)
		"bamboo_cluster":
			for i in 7:
				var x := (i%3-1)*0.3+(0.12 if i==6 else 0.0)
				var z := (floori(i/3.0)-1)*0.3
				for j in 5:
					var y := 0.57+j*(0.424+0.07*(i%3))
					_band(p,Vector3(x,y,z),0.065-j*0.003,0.009,MATS["bamboo"])
		"paper_lantern":
			for i in range(-6,7):
				var dy := i*0.059
				_band(p,Vector3(0.62,1.42+dy,0),0.345*sqrt(1.0-pow(dy/0.418,2)),0.008,dark)
			for y in [1.02,1.82]:
				cylm(p,Vector3(0.62,y,0),0.147,0.147,0.065,iron)
		"bonsai":
			for y in [1.004,1.225]:
				_band(p,Vector3.UP*y,0.39+(y-1)*0.32,0.019,brass)
			for i in 7:
				var a := TAU*i/7
				beam(p,Vector3(0.07,1.41,0),Vector3(cos(a)*0.29,1.24,sin(a)*0.28),0.029,dark)
			beam(p,Vector3(-0.125,1.94,0),Vector3(0.1,2.37,-0.06),0.039,dark)
		"lollipop":
			var candy: Node = p.get_child(0)
			for child in candy.get_children():
				if child is MeshInstance3D and child.mesh is TorusMesh:
					child.free()
			var last := Vector3(0,2.2655,0.078)
			for i in range(1,75):
				var t := i/74.0
				var point := Vector3(cos(t*TAU*3.3)*t*0.47,2.2655+sin(t*TAU*3.3)*t*0.47,0.08)
				beam(p,last,point,0.033,MATS["cream"],8)
				last=point
		"cupcake":
			for i in 26:
				var a := i*TAU/26
				var d := Vector3(cos(a),0,sin(a))
				beam(p,d*0.435+Vector3.UP*0.015,d*0.605+Vector3.UP*0.78,0.014,MATS["cream"],6)
		"candy_cane":
			for cane in p.get_children():
				if not cane is Node3D or cane.get_child_count()!=13: continue
				var h: float = cane.get_child(0).position.y*14
				var red: Material = cane.get_child(0).mesh.material
				var cream: Material = cane.get_child(1).mesh.material
				for i in range(12,6,-1):
					cane.get_child(i).free()
				var last := Vector3.UP*h
				for i in range(1,25):
					var angle := PI*i/24
					var at := Vector3(0.34-0.34*cos(angle),h+0.34*sin(angle),0)
					var m: Material = cream if floori((i-1)/4.0)%2==0 else red
					var pad := (at-last).normalized()*0.006
					beam(cane,last-pad,at+pad,0.085,m,16)
					last=at
		"gumdrop":
			for i in 56:
				var a := i*2.399963
				var y := 0.095+0.92*(i%13)/13.0
				var crystal := boxm(p,Vector3(cos(a)*(0.58-y*0.384),y,sin(a)*(0.58-y*0.384)),Vector3(0.029,0.026,0.026),MATS["cream"])
				crystal.rotation = Vector3(a,a*0.31,a*0.59)
		"gingerbread":
			for s in [-1,1]:
				for i in 6:
					var x := 0.38+i*0.072
					var y := 1.28-(x-0.55)*0.35
					spherem(p,Vector3(x*s,y+0.028*sin(2*i),0.122),0.026,MATS["cream"])
				boxm(p,Vector3(0.263*s,0.193,0.12),Vector3(0.27,0.048,0.035),MATS["cream"],Vector3(0,0,0.14*s))
		"ice_cream":
			var waffle := mat(Color("a55b26"),0.65)
			for i in 10:
				for winding in [-1,1]:
					var last := Vector3.ZERO
					for j in 11:
						var a: float = i*TAU/10+winding*j*0.15
						var y := 0.15+j*0.107
						var pt := Vector3(cos(a)*(0.101+0.29*y),y,sin(a)*(0.101+0.29*y))
						if j>0: beam(p,last,pt,0.009,waffle,6)
						last=pt
			beam(p,Vector3.UP*2.54,Vector3(0.113,2.71,0),0.018,dark)
		"cactus":
			for i in 11:
				var d := Vector3(cos(i*TAU/11),0,sin(i*TAU/11))
				beam(p,d*0.29+Vector3.UP*0.07,d*0.25+Vector3.UP*1.8,0.017,MATS["foliage2"])
				for j in 5:
					var pt := d*(0.29-0.007*j)+Vector3.UP*(0.22+j*0.315)
					beam(p,pt,pt+d*0.052+Vector3.UP*0.048,0.006,MATS["cream"],5)
		"hay_bale":
			for strap in p.get_children():
				if strap is MeshInstance3D and strap.mesh is TorusMesh:
					strap.rotation.x=PI/2
			for r in [0.06,0.157,0.237,0.33,0.41,0.504]:
				_band(p,Vector3(0,0.55,0.51 if r<0.35 else 0.478),r,0.011,rope,face)
		"water_trough":
			for x in [-0.753,-0.41,0.41,0.753]:
				boxm(p,Vector3(x,0.419,0.4),Vector3(0.048,0.55,0.036),iron)
				for y in [0.224,0.62]:
					_stud(p,Vector3(x,y,0.421),0.016,brass)
			_band(p,Vector3(1.25,0.806,0.25),0.312,0.016,iron)
		"wanted_board":
			for x in [-0.48,0.0,0.48]:
				for s in [-1,1]:
					_stud(p,Vector3(x+0.147*s,1.83,0.096),0.018,brass)
				boxm(p,Vector3(x,1.719,0.138),Vector3(0.245,0.029,0.023),dark)
				boxm(p,Vector3(x,1.772,0.121),Vector3(0.158,0.09,0.079),dark)
		"windmill":
			for blade in p.get_child(0).get_children():
				if blade is MeshInstance3D and blade.mesh is TorusMesh:
					blade.rotation.x=PI/2
			var hub := Vector3(0,3.25,0.42)
			for i in 8:
				var d := Vector3(cos(i*PI/4+0.2),sin(i*PI/4+0.2),0)
				beam(p,hub,hub+d*1.22,0.026,iron)
			for j in 3:
				var y := j*0.78
				var x := 0.55-y*0.137
				for s in [-1,1]:
					beam(p,Vector3(s*x,y,x),Vector3(-s*(x-0.11),y+0.78,x-0.11),0.028,iron)
		"horseshoe_post":
			for part in p.get_children():
				if part is MeshInstance3D and part.mesh is TorusMesh:
					part.free()
			var last := Vector3.ZERO
			for i in 29:
				var a := PI*(0.78+i*1.44/28.0)
				var pos := Vector3(-0.28+0.232*cos(a),1.42+0.275*sin(a),0.113)
				if i>0: beam(p,last,pos,0.042,iron)
				if i%4==2: _stud(p,pos+Vector3.BACK*0.042,0.017,brass)
				last=pos
			for h in [0.38,0.424,0.468]:
				_band(p,Vector3.UP*h,0.092,0.02,rope)
	_finish_solids(p)
