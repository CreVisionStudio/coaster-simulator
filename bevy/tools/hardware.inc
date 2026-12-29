
# Mount fittings in the original local frames, so the gate hinges and
# panel interaction targets do not change.
func _leaf_fittings(pivot: Node3D, side: float, span: float, secondary: bool) -> void:
	var nickel := mat(Color("a6aa9f"),0.3,0.69)
	var iron: Material = MATS["steel_dark"]
	if secondary:
		for y in [0.32,0.92]:
			cylm(pivot,Vector3.UP*y,0.055,0.055,0.20,iron)
		boxm(pivot,Vector3(side*0.04,0.61,0),Vector3(0.06,1,0.06),MATS["wood_dark"])
		boxm(pivot,Vector3(side*(span-0.14),0.78,0.045),Vector3(0.16,0.24,0.025),iron)
	for y in [0.32,0.92]:
		for dy in [-0.084,0.084]:
			cylm(pivot,Vector3.UP*(y+dy),0.061,0.061,0.021,nickel,Vector3.ZERO,20)
		boxm(pivot,Vector3(0.067*side,y,0.035),Vector3(0.128,0.067,0.016),iron)
		_stud(pivot,Vector3(0.094*side,y,0.046),0.014,nickel)
	for x in [span-0.194,span-0.086]:
		for y in [0.692,0.868]:
			_stud(pivot,Vector3(x*side,y,0.058),0.01,nickel)
	for i in 3:
		for y in [0.21,1.0]:
			cylm(pivot,Vector3((0.2+0.19*i)*side,y,0),0.035,0.034,0.052,iron,Vector3.ZERO,12)
	_finish_solids(pivot)

func _panel_fittings(p: Node3D, origin: Vector3, tilt: float) -> void:
	var satin := mat(Color("bcc4c4"),0.31,0.74)
	var gasket := mat(Color("141b21"),0.64)
	var dark := mat(Color("253638"),0.31,0.47)
	var ivory := mat(Color("f6ecce"),0.34)
	var brass := mat(Color("d6a460"),0.29,0.68)
	var plate := Node3D.new()
	p.add_child(plate)
	plate.position=origin
	plate.rotation.x=tilt
	for s in [-1,1]:
		boxm(plate,Vector3(0.884*s,0.054,0),Vector3(0.034,0.052,0.989),brass)
		boxm(plate,Vector3(0.526*s,0.068,-0.26),Vector3(0.038,0.064,0.36),dark)
		boxm(plate,Vector3(0,0.068,-0.26+s*0.164),Vector3(1.045,0.064,0.032),dark)
		for h in [-0.422,-0.098]:
			cylm(plate,Vector3(0.525*s,0.101,h),0.009,0.009,0.006,satin,Vector3.ZERO,6)
		for z in [-0.40,-0.18]:
			_band(plate,Vector3(0.74*s,0.081,z),0.056,0.009,satin)
		for z in [-0.447,-0.012,0.387]:
			cylm(plate,Vector3(0.837*s,0.055,z),0.013,0.013,0.012,satin,Vector3.ZERO,6)
	# Engraved legends are static labels. Never bake a simulated ride state.
	for i in 4:
		var x := (i-1.5)*0.44
		var r: float = [0.095,0.095,0.11,0.13][i]
		_band(plate,Vector3(x,0.076,0.17),r+0.021,0.013,satin)
		_band(plate,Vector3(x,0.131,0.17),r-0.012,0.003,gasket)
		var label := boxm(plate,Vector3(x,0.059,-0.031),Vector3(0.305,0.014,0.082),dark)
		var legend := _carved_text(label,Vector3.UP*0.009,["OPEN","CLOSE","SIGNAL","GO"][i],0.039,0,ivory,0.234,0.058)
		legend.rotation.x=-PI/2
	for y in [0.293,0.801]:
		cylm(p,Vector3(-0.668,y,0.397),0.029,0.029,0.148,satin)
		for dy in [-0.041,0.041]:
			_band(p,Vector3(-0.668,y+dy,0.397),0.03,0.004,gasket)
	for i in 4:
		boxm(p,Vector3(-0.42,0.318+i*0.09,0.402),Vector3(0.559,0.019,0.045),dark,Vector3(0.39,0,0))
	for x in [-0.78,0.78]:
		for y in [0.18,1.0]:
			_stud(p,Vector3(x,y,0.364),0.018,satin)
	for y in [0.47,0.69]:
		beam(p,Vector3(0.56,y,0.385),Vector3(0.56,y,0.473),0.024,dark)
	beam(p,Vector3(0.56,0.47,0.473),Vector3(0.56,0.69,0.473),0.026,satin,18)
	_finish_solids(p)
