
func _tin_lid(p: Node, top: Vector3, metal: Material) -> void:
	cylm(p,top,0.132,0.132,0.013,metal,Vector3.ZERO,32)
	cylm(p,top+Vector3.UP*0.008,0.111,0.111,0.004,MATS["steel_dark"],Vector3.ZERO,32)
	cylm(p,top+Vector3.UP*0.011,0.099,0.099,0.005,metal,Vector3.ZERO,32)
	boxm(p,top+Vector3(0,0.018,0.016),Vector3(0.034,0.009,0.074),MATS["steel_dark"])

func _snack_trim(p: Node, at: Vector3) -> void:
	var oak: Material = MATS["wood_dark"]
	var steel := mat(Color("acb2b3"),0.32,0.76)
	var stripe := [mat(Color("c95343")),mat(Color("ffe3b3"))]
	for side in [-1,1]:
		var post := at+Vector3(side*2.21,0,1.57)
		cylm(p,post+Vector3.UP*1.27,0.048,0.055,2.54,oak)
		for y in [0.1,1.08,2.35]:
			cylm(p,post+Vector3.UP*y,0.071,0.071,0.102,steel)
		beam(p,post+Vector3.UP*1.96,post+Vector3(0,2.34,0.69),0.034,oak)
	beam(p,at+Vector3(-2.58,2.33,2.32),at+Vector3(2.58,2.33,2.32),0.038,oak)
	# Canvas hems follow the stripe spacing of the sloping roof.
	for i in range(-5,6):
		var half := 0.123 if absi(i)==5 else 0.26
		var x := signi(i)*(2.60-half) if absi(i)==5 else i*0.525
		for j in 8:
			var t := (j+0.5)/8.0
			var drop := 0.115+0.083*sin(PI*t)
			boxm(p,at+Vector3(x+half*(2*t-1),2.40-drop/2,2.363+0.013*sin(TAU*t)),Vector3(half/4+0.004,drop,0.041),stripe[absi(i)%2])
	for i in 6:
		_tin_lid(p,at+Vector3(-1.8+i*0.72,1.53,1.35),steel)
	for i in 15:
		boxm(p,at+Vector3((i-7)*0.30,0.51,1.315),Vector3(0.292,0.94,0.042),MATS["wood_counter"])
	for y in [0.13,0.92,2.11]:
		boxm(p,at+Vector3(0,y,1.36),Vector3(4.54,0.089,0.09),oak)

func _goods_trim(p: Node, at: Vector3) -> void:
	var oak: Material = MATS["wood_dark"]
	var bronze := mat(Color("ba9456"),0.38,0.68)
	for side in [-1,1]:
		var foot := at+Vector3(3.58,0,side*2.36)
		boxm(p,foot+Vector3.UP*1.46,Vector3(0.16,2.92,0.16),oak)
		beam(p,foot+Vector3.UP*2.0,foot+Vector3(1.18,2.53,0),0.055,oak)
		for y in [0.16,1.0,2.12,2.71]:
			boxm(p,foot+Vector3.UP*y,Vector3(0.19,0.088,0.19),bronze)
		for i in 8:
			var q := at+Vector3(3.23,3.06,side*(0.19+i*0.36))
			beam(p,q,q+Vector3(-3.23,1.44,0),0.058,oak)
	for row in 3:
		var shelf := at+Vector3(3.30,1.55+row*0.55,0)
		boxm(p,shelf+Vector3(0.163,0,0),Vector3(0.026,0.039,4.2),bronze)
		for col in 7:
			_tin_lid(p,shelf+Vector3(0,0.43,-1.8+col*0.6),bronze)
	for z in [-1.93,-0.67,0.67,1.93]:
		beam(p,at+Vector3(3.25,0.42,z),at+Vector3(3.71,0.91,z),0.051,oak)
