
# Unit meshes are reused by all instances. Sample the displaced surface
# on either side of the tangent to keep normals continuous across UV seams.
func _botanic_point(v: Vector3, kind: String) -> Vector3:
	var n := v.normalized()
	var a := atan2(n.z,n.x)
	var r := Vector2(n.x,n.z).length()
	match kind:
		"outcrop":
			var relief := 0.061*sin(4.2*n.x+2.1*n.z)*cos(5*n.y-2*n.z)+0.029*sin(7*n.z+4*n.x)
			var q := n*(0.5+relief)
			q.y = (q.y+0.06*n.x-0.03*n.z)/(1+0.9*q.y*q.y)
			return q
		"shrub":
			return n*(0.48+0.048*sin(a*5+3*n.y)*r+0.032*cos(n.x*9+n.z*3)*sin(8*n.y))
		"bloom":
			var petal := 0.5+0.5*cos(7*a)
			return Vector3(n.x*(0.42+petal*0.17),n.y*0.21+r*r*(0.29+0.14*petal),n.z*(0.42+petal*0.17))
		"blade":
			var t := (n.y+1)*0.5
			return Vector3(n.x*(1.0-t)*0.71+2.6*t*t,0.5*n.y,n.z*0.16+0.22*t*t)
		"lance":
			return Vector3(n.x*0.55,n.y*0.19+0.44*n.z*n.z+0.29*n.x*n.x,n.z*(0.51-0.13*n.x))
	return v

func _botanic_mesh(kind: String) -> ArrayMesh:
	var shape := SphereMesh.new()
	shape.radial_segments = {"bloom":28,"blade":4,"lance":10}.get(kind,16)
	shape.rings = 2 if kind=="blade" else 5 if kind=="lance" else 9
	var arrays := shape.get_mesh_arrays()
	var vertices: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var normals: PackedVector3Array = arrays[Mesh.ARRAY_NORMAL]
	for i in vertices.size():
		var v := vertices[i].normalized()
		var t := v.cross(Vector3.UP if absf(v.y)<0.95 else Vector3.RIGHT).normalized()
		var b := v.cross(t)
		var dx := _botanic_point(v+0.003*t,kind)-_botanic_point(v-0.003*t,kind)
		var dy := _botanic_point(v+0.003*b,kind)-_botanic_point(v-0.003*b,kind)
		normals[i] = dx.cross(dy).normalized()
		vertices[i] = _botanic_point(v,kind)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_NORMAL] = normals
	arrays[Mesh.ARRAY_TANGENT] = null
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES,arrays)
	return mesh

# Cache per source mesh. Preserve material slots, UV islands and leaf card
# backs. Smooth nearby facets only on solid parts of each imported plant.
var _forest_meshes := {}
func _forest_finish(node: Node, species: String) -> void:
	if not node:
		return
	if node is MeshInstance3D and node.mesh:
		var src: Mesh = node.mesh
		if not _forest_meshes.has(src):
			var dest := ArrayMesh.new()
			var bounds := src.get_aabb()
			var seed_v := float(species.hash()%1000)*0.01
			for si in src.get_surface_count():
				var arrays := src.surface_get_arrays(si)
				var vertices: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
				var normals: PackedVector3Array = arrays[Mesh.ARRAY_NORMAL]
				var m := src.surface_get_material(si)
				var leaf := m != null and m.resource_name.contains("Leaves")
				var smooth := 0.43 if species.contains("rock") else 0.76
				var groups := {}
				for i in vertices.size():
					var v := vertices[i]
					var h := clampf((v.y-bounds.position.y)/maxf(0.001,bounds.size.y),0,1)
					if leaf:
						# Irregular bough droop, stronger at the tips.
						var radial := Vector2(v.x,v.z)
						var offset := 0.036*sin(5*radial.angle()+seed_v+2*v.y)-0.049
						vertices[i].y += radial.length()*offset
					else:
						var key := Vector3i((v*10000).round())
						if not groups.has(key):
							groups[key] = []
						groups[key].append(i)
						if m != null and m.resource_name.begins_with("Bark"):
							var flare := 1+0.28*pow(1-h,16)*cos(3*atan2(v.z,v.x)+seed_v)*cos(3*atan2(v.z,v.x)+seed_v)
							vertices[i] = Vector3(v.x*flare,v.y,v.z*flare)
				var original := normals.duplicate()
				for group in groups.values():
					if group.size()<2:
						continue
					for i in group:
						var avg := Vector3.ZERO
						for j in group:
							if original[i].dot(original[j])>0.21:
								avg += original[j]
						normals[i] = original[i].lerp(avg.normalized(),smooth).normalized()
				arrays[Mesh.ARRAY_VERTEX] = vertices
				arrays[Mesh.ARRAY_NORMAL] = normals
				dest.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES,arrays)
				dest.surface_set_material(si,m)
			_forest_meshes[src] = dest
		node.mesh = _forest_meshes[src]
	for child in node.get_children():
		_forest_finish(child,species)

func _outcrop(parent: Node, pos: Vector3, radius: float, material: Material, squash: Vector3) -> MeshInstance3D:
	var stone := MeshInstance3D.new()
	stone.mesh = _detail_mesh("outcrop")
	stone.material_override = material
	stone.position = pos
	stone.scale = 2.0*radius*squash
	parent.add_child(stone)
	return stone
