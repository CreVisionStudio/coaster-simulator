
# Derive each bay from the actual wall dimensions. No random stream changes.
func _city_trim(pos: Vector3, w: float, h: float, d: float, yaw: float, facade: Material) -> void:
	var brick: bool = facade == MATS["brick"]
	var modern: bool = facade == MATS["facade2"]
	var pale: bool = facade == MATS["facade3"]
	var sill := mat(Color("b5aca0") if brick else Color("b0b5b3") if modern else Color("d4c6ad"),0.66)
	var frame := mat(Color("394449") if modern else Color("584a41"),0.48,0.38)
	var glass: Array[Material] = []
	for color in ["425965","364756","576872","6c7779","404b52"]:
		glass.append(mat(Color(color),0.23,0.28))
	var floors := maxi(2,roundi(h/(3.6 if modern else 3.1)))
	var rise := h/floors
	var seed_v := roundi(pos.x*31+pos.z*127)
	for wall in 4:
		var angle := yaw+wall*PI/2
		var xf := Basis(Vector3.UP,angle)
		var span := d if wall%2 else w
		var at := pos+xf.z*(w if wall%2 else d)*0.5
		var count := maxi(3,roundi((span-0.9)/(2.2 if brick else 2.85)))
		var pitch := (span-0.9)/count
		var width := pitch*(0.94 if modern else 0.6 if brick else 0.74)
		var height := rise*(0.72 if modern else 0.55)
		var rot := Vector3(0,angle,0)
		_detail_part("box",at+xf.y*(h+0.63),Vector3(span+0.24,0.28,0.18),sill,rot)
		_detail_part("box",at+xf.y*(h-0.24),Vector3(span+0.24,0.21,0.32),frame,rot)
		for floor_id in floors:
			var band := at+xf.y*rise*(floor_id+0.51)
			if modern or pale:
				_detail_part("box",band-xf.y*(height/2+0.13),Vector3(span,0.16,0.29),sill,rot)
			for bay in count:
				var center := band+xf.x*((bay-(count-1)*0.5)*pitch)
				var pane: Material = glass[absi(seed_v+wall*73+bay*19+floor_id*37+bay*floor_id*3)%glass.size()]
				_detail_part("box",center,Vector3(width, height,0.18),frame,rot)
				_detail_part("box",center+xf.z*0.095,Vector3(width-0.18,height-0.18,0.036),pane,rot)
				if not modern and not pale:
					_detail_part("box",center-xf.y*(height/2),Vector3(width+0.22,0.13,0.44),sill,rot)
				if not brick:
					_detail_part("box",center+xf.z*0.132,Vector3(0.065,height,0.066),frame,rot)
		var pipe := at+xf.x*(span/2-0.17)+xf.z*0.2
		beam(self,pipe,pipe+xf.y*h,0.079,frame,12)
