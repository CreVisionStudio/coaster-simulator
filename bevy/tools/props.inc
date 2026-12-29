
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
	_finish_solids(p)
