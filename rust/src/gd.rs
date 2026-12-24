//! Dynamic GDScript-value layer.
//!
//! The generated code was mechanically converted from GDScript, where every
//! value is dynamically typed. `V` wraps a Godot `Variant` and provides the
//! operations GDScript allows on any value (arithmetic via
//! `Variant::evaluate`, method calls via `Variant::call`, property/index
//! access, truthiness), so converted code keeps its original semantics
//! while satisfying the Rust type checker. Typed hot paths can be carved
//! out of this layer incrementally.

use godot::builtin::VariantOperator;
use godot::classes::{ClassDb, Object};
use godot::prelude::*;
use std::ops::{Add, AddAssign, BitAnd, BitOr, BitXor, Div, DivAssign, Mul, MulAssign, Neg, Not, Rem, RemAssign, Sub, SubAssign};

/// Interned StringName cache. Every dynamic call/property access used to
/// re-intern its name through StringName::from(&str); names are string
/// literals from generated code, so the cache stays small.
pub fn sn(name: &str) -> StringName {
	use std::cell::RefCell;
	use std::collections::HashMap;
	thread_local! {
		static CACHE: RefCell<HashMap<String, StringName>> = RefCell::new(HashMap::new());
	}
	CACHE.with(|c| {
		if let Some(v) = c.borrow().get(name) {
			return v.clone();
		}
		let v = StringName::from(name);
		c.borrow_mut().insert(name.to_string(), v.clone());
		v
	})
}

#[derive(Clone, Debug)]
pub struct V(pub Variant);

impl V {
	#[inline]
	pub fn nil() -> Self {
		V(Variant::nil())
	}
	#[inline]
	pub fn is_nil(&self) -> bool {
		self.0.is_nil()
	}
	#[inline]
	pub fn truthy(&self) -> bool {
		match self.0.get_type() {
			VariantType::NIL => false,
			VariantType::BOOL => self.0.try_to::<bool>().unwrap_or(false),
			VariantType::INT => self.0.try_to::<i64>().unwrap_or(0) != 0,
			VariantType::FLOAT => self.0.try_to::<f64>().unwrap_or(0.0) != 0.0,
			_ => self.0.booleanize(),
		}
	}
	#[inline]
	pub fn to_f64(&self) -> f64 {
		match self.0.get_type() {
			VariantType::FLOAT => self.0.try_to::<f64>().unwrap_or(0.0),
			VariantType::INT => self.0.try_to::<i64>().unwrap_or(0) as f64,
			VariantType::BOOL => {
				if self.0.try_to::<bool>().unwrap_or(false) { 1.0 } else { 0.0 }
			}
			_ => self.0.try_to_relaxed::<f64>().unwrap_or(0.0),
		}
	}
	#[inline]
	pub fn to_i64(&self) -> i64 {
		match self.0.get_type() {
			VariantType::INT => self.0.try_to::<i64>().unwrap_or(0),
			VariantType::FLOAT => self.0.try_to::<f64>().unwrap_or(0.0) as i64,
			VariantType::BOOL => {
				if self.0.try_to::<bool>().unwrap_or(false) { 1 } else { 0 }
			}
			_ => self.0.try_to_relaxed::<i64>().unwrap_or(0),
		}
	}
	#[inline]
	pub fn to_bool(&self) -> bool {
		self.truthy()
	}
	pub fn to_gstring(&self) -> GString {
		self.0.stringify()
	}
	pub fn type_name(&self) -> String {
		format!("{:?}", self.0.get_type())
	}
	/// Variant::try_to is relaxed: e.g. PackedStringArray converts to
	/// PackedFloat32Array (strings -> 0.0), Dictionary to Array, etc.
	/// GDScript semantics need exact-type checks before converting.
	pub fn strict<T: FromGodot>(&self, t: VariantType) -> Result<T, godot::meta::error::ConvertError> {
		if self.0.get_type() != t {
			// Force a conversion error via a nil variant.
			return Variant::nil().try_to::<T>();
		}
		self.0.try_to::<T>()
	}

	#[inline]
	fn eval(&self, rhs: &V, op: VariantOperator) -> V {
		// Fast path: GDScript numeric arithmetic without Variant::evaluate.
		// Semantics mirror GDScript: int op int stays int (truncating
		// division/modulo), any float operand makes it float. Division
		// or modulo by zero falls through to Variant::evaluate, which
		// reports the error and yields nil here.
		use VariantOperator as O;
		let lt = self.0.get_type();
		let rt = rhs.0.get_type();
		let lnum = lt == VariantType::INT || lt == VariantType::FLOAT;
		let rnum = rt == VariantType::INT || rt == VariantType::FLOAT;
		if lnum && rnum {
			if lt == VariantType::INT && rt == VariantType::INT {
				let (a, b) = (self.to_i64(), rhs.to_i64());
				let r = match op {
					O::ADD => Some(a.wrapping_add(b)),
					O::SUBTRACT => Some(a.wrapping_sub(b)),
					O::MULTIPLY => Some(a.wrapping_mul(b)),
					O::DIVIDE if b != 0 => Some(a.wrapping_div(b)),
					O::MODULO if b != 0 => Some(a.wrapping_rem(b)),
					_ => None,
				};
				if let Some(r) = r {
					return V::from(r);
				}
			} else {
				let (a, b) = (self.to_f64(), rhs.to_f64());
				let r = match op {
					O::ADD => Some(a + b),
					O::SUBTRACT => Some(a - b),
					O::MULTIPLY => Some(a * b),
					O::DIVIDE => Some(a / b),
					O::MODULO => Some(a % b),
					_ => None,
				};
				if let Some(r) = r {
					return V::from(r);
				}
			}
		}
		if op == O::NEGATE {
			if lt == VariantType::INT {
				return V::from(self.to_i64().wrapping_neg());
			}
			if lt == VariantType::FLOAT {
				return V::from(-self.to_f64());
			}
		}
		// Vector3/Vector2/Color arithmetic (geometry hot paths).
		if lt == VariantType::VECTOR3 {
			if let Ok(a) = self.strict::<Vector3>(VariantType::VECTOR3) {
				if rt == VariantType::VECTOR3 {
					if let Ok(b) = rhs.strict::<Vector3>(VariantType::VECTOR3) {
						match op {
							O::ADD => return V::from(a + b),
							O::SUBTRACT => return V::from(a - b),
							_ => {}
						}
					}
				} else if rnum {
					let b = rhs.to_f64() as f32;
					match op {
						O::MULTIPLY => return V::from(a * b),
						O::DIVIDE if b != 0.0 => return V::from(a / b),
						_ => {}
					}
				} else if op == O::NEGATE {
					return V::from(-a);
				}
			}
		}
		if rt == VariantType::VECTOR3 && lnum && op == O::MULTIPLY {
			if let Ok(b) = rhs.strict::<Vector3>(VariantType::VECTOR3) {
				return V::from(b * (self.to_f64() as f32));
			}
		}
		if lt == VariantType::VECTOR2 {
			if let Ok(a) = self.strict::<Vector2>(VariantType::VECTOR2) {
				if rt == VariantType::VECTOR2 {
					if let Ok(b) = rhs.strict::<Vector2>(VariantType::VECTOR2) {
						match op {
							O::ADD => return V::from(a + b),
							O::SUBTRACT => return V::from(a - b),
							_ => {}
						}
					}
				} else if rnum {
					let b = rhs.to_f64() as f32;
					match op {
						O::MULTIPLY => return V::from(a * b),
						O::DIVIDE if b != 0.0 => return V::from(a / b),
						_ => {}
					}
				} else if op == O::NEGATE {
					return V::from(-a);
				}
			}
		}
		match self.0.evaluate(&rhs.0, op) {
			Some(v) => V(v),
			None => V::nil(),
		}
	}
	#[inline]
	fn eval_bool(&self, rhs: &V, op: VariantOperator) -> bool {
		use VariantOperator as O;
		let lt = self.0.get_type();
		let rt = rhs.0.get_type();
		let lnum = lt == VariantType::INT || lt == VariantType::FLOAT;
		let rnum = rt == VariantType::INT || rt == VariantType::FLOAT;
		if lnum && rnum {
			if lt == VariantType::INT && rt == VariantType::INT {
				let (a, b) = (self.to_i64(), rhs.to_i64());
				return match op {
					O::EQUAL => a == b,
					O::NOT_EQUAL => a != b,
					O::LESS => a < b,
					O::LESS_EQUAL => a <= b,
					O::GREATER => a > b,
					O::GREATER_EQUAL => a >= b,
					_ => self.eval(rhs, op).truthy(),
				};
			}
			let (a, b) = (self.to_f64(), rhs.to_f64());
			return match op {
				O::EQUAL => a == b,
				O::NOT_EQUAL => a != b,
				O::LESS => a < b,
				O::LESS_EQUAL => a <= b,
				O::GREATER => a > b,
				O::GREATER_EQUAL => a >= b,
				_ => self.eval(rhs, op).truthy(),
			};
		}
		if lt == rt && (lt == VariantType::BOOL || lt == VariantType::STRING || lt == VariantType::NIL) {
			let eq = match lt {
				VariantType::BOOL => self.truthy() == rhs.truthy(),
				VariantType::STRING => self.to_gstring() == rhs.to_gstring(),
				_ => true,
			};
			return match op {
				O::EQUAL => eq,
				O::NOT_EQUAL => !eq,
				_ => self.eval(rhs, op).truthy(),
			};
		}
		self.eval(rhs, op).truthy()
	}

	fn log_once(msg: &str) {
		use std::cell::RefCell;
		use std::collections::HashSet;
		thread_local! {
			static SEEN: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
		}
		if SEEN.with(|s| s.borrow_mut().insert(msg.to_string())) {
			godot::global::godot_error!("[gd] {msg} (further occurrences suppressed)");
		}
	}

	#[track_caller]
	fn log_missing(&self, type_name: &str, method: &str) {
		use std::cell::RefCell;
		use std::collections::HashSet;
		thread_local! {
			static SEEN: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
		}
		let key = format!("{type_name}.{method}");
		let first = SEEN.with(|s| s.borrow_mut().insert(key.clone()));
		if first {
			let detail = if let Ok(obj) = self.strict::<Gd<Object>>(VariantType::OBJECT) {
				format!("class={} has_method={}", obj.get_class(), obj.has_method(method))
			} else {
				format!("value={}", self.0.stringify())
			};
			let loc = std::panic::Location::caller();
			godot::global::godot_error!(
				"[gd] method not found: {key} {detail} at {}:{} (returning nil, further occurrences suppressed)",
				loc.file(), loc.line()
			);
		}
	}

	/// GDScript method call on any value: `x.foo(a, b)`.
	#[track_caller]
	pub fn callm(&self, method: &str, args: Vec<V>) -> V {
		if method == "add_surface_from_arrays" && std::env::var("GD_DEBUG_MESH").is_ok() {
			if let Some(a) = args.get(1) {
				let desc: Vec<String> = a.iter().into_iter().map(|e| format!("{}:{}", e.type_name(), e.callm("size", vec![]).to_i64())).collect();
				eprintln!("[mesh] {}:{} {:?}", std::panic::Location::caller().file(), std::panic::Location::caller().line(), desc);
			}
		}
		if method == "add_child" && args.first().map(|a| a.is_nil() || (a.0.get_type() == VariantType::OBJECT && a.strict::<Gd<Object>>(VariantType::OBJECT).is_err())).unwrap_or(false) {
			Self::log_once(&format!("add_child(nil) at {}:{}", std::panic::Location::caller().file(), std::panic::Location::caller().line()));
			return V::nil();
		}
		// Variant::call panics on nil receivers / missing methods, which
		// in GDScript is a (non-fatal) runtime error returning null.
		// Mirror GDScript: log once per (type, method) and return nil,
		// instead of panicking every frame.
		if self.is_nil() {
			self.log_missing("Nil", method);
			return V::nil();
		}
		// No has_method pre-check: it re-interned the name and walked the
		// class hierarchy on every call. Variant::call below panics on a
		// missing method, which catch_unwind turns into log-once + nil.
		// VarDictionary/Array/String/Object all dispatch through Variant::call.
		// A few GDScript builtins differ in name or are missing there.
		match method {
			"size" | "length" => {
				if let Ok(a) = self.strict::<Array<Variant>>(VariantType::ARRAY) {
					return V::from(a.len() as i64);
				}
				if let Ok(d) = self.strict::<VarDictionary>(VariantType::DICTIONARY) {
					return V::from(d.len() as i64);
				}
				if let Ok(s) = self.strict::<GString>(VariantType::STRING) {
					return V::from(s.len() as i64);
				}
			}
			"is_empty" => {
				// Objects (Image etc.) have their own is_empty();
				// only containers fall back to size()==0.
				if self.0.get_type() != VariantType::OBJECT {
					return V::from(self.callm("size", vec![]).to_i64() == 0);
				}
			}
			"has" | "contains" if args.len() == 1 && self.0.get_type() != VariantType::STRING => {
				if let Ok(d) = self.strict::<VarDictionary>(VariantType::DICTIONARY) {
					return V::from(d.contains_key(&args[0].0));
				}
				// Array.contains is GDScript-only sugar; Variant call
				// has no such method, so scan manually.
				for item in self.iter() {
					if item == args[0] {
						return V::from(true);
					}
				}
				return V::from(false);
			}
			"get" if args.len() == 1 => {
				// Packed*Array.get(i) / Array.get(i): index access.
				if self.0.get_type() != VariantType::OBJECT {
					return self.idx(args[0].clone());
				}
			}
			"get" if args.len() == 2 => {
				// VarDictionary.get(key, default)
				if let Ok(d) = self.strict::<VarDictionary>(VariantType::DICTIONARY) {
					return match d.get(&args[0].0) {
						Some(v) => V(v),
						None => args[1].clone(),
					};
				}
			}
			_ => {}
		}
		// Stack buffer for the common small-arity call (fixed-size,
		// allocation-free hot path, cf. disnana/GPT-6.3 native/sim.rs).
		// Builtin types (Dictionary/Array/String/Vector...) have no
		// has_method guard above and Variant::call panics on missing
		// methods. Catch it, log once, return nil like GDScript.
		let this = self.0.clone();
		let m = sn(method);
		let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
			match args.len() {
				0 => this.call(&m, &[]),
				1 => this.call(&m, &[args[0].0.clone()]),
				2 => this.call(&m, &[args[0].0.clone(), args[1].0.clone()]),
				3 => this.call(&m, &[args[0].0.clone(), args[1].0.clone(), args[2].0.clone()]),
				4 => this.call(&m, &[args[0].0.clone(), args[1].0.clone(), args[2].0.clone(), args[3].0.clone()]),
				_ => {
					let raw: Vec<Variant> = args.iter().map(|a| a.0.clone()).collect();
					this.call(&m, &raw)
				}
			}
		}));
		match result {
			Ok(v) => V(v),
			Err(_) => {
				self.log_missing(&self.type_name(), method);
				V::nil()
			}
		}
	}

	/// GDScript property read: `x.foo`.
	pub fn prop(&self, name: &str) -> V {
		// Builtin value types first (Vector3.x, Color.r, ...).
		match name {
			"x" | "y" | "z" | "w" => {
				if let Ok(v) = self.strict::<Vector3>(VariantType::VECTOR3) {
					return V::from(match name { "x" => v.x, "y" => v.y, _ => v.z } as f64);
				}
				if let Ok(v) = self.strict::<Vector2>(VariantType::VECTOR2) {
					return V::from(match name { "x" => v.x, _ => v.y } as f64);
				}
				if let Ok(v) = self.strict::<Vector4>(VariantType::VECTOR4) {
					return V::from(match name { "x" => v.x, "y" => v.y, "z" => v.z, _ => v.w } as f64);
				}
				if let Ok(v) = self.strict::<Basis>(VariantType::BASIS) {
					return V::from(match name { "x" => v.rows[0], "y" => v.rows[1], _ => v.rows[2] });
				}
			}
			"r" | "g" | "b" | "a" => {
				if let Ok(c) = self.strict::<Color>(VariantType::COLOR) {
					return V::from(match name { "r" => c.r, "g" => c.g, "b" => c.b, _ => c.a } as f64);
				}
			}
			"origin" => {
				if let Ok(t) = self.strict::<Transform3D>(VariantType::TRANSFORM3D) {
					return V::from(t.origin);
				}
			}
			"basis" => {
				if let Ok(t) = self.strict::<Transform3D>(VariantType::TRANSFORM3D) {
					return V::from(t.basis);
				}
			}
			"position" | "size" | "end" => {
				if let Ok(r) = self.strict::<Rect2>(VariantType::RECT2) {
					return V::from(match name { "position" => r.position, "size" => r.size, _ => r.end() });
				}
				if let Ok(a) = self.strict::<Aabb>(VariantType::AABB) {
					return V::from(match name { "position" => a.position, "size" => a.size, _ => a.end() });
				}
			}
			_ => {}
		}
		if let Ok(d) = self.strict::<VarDictionary>(VariantType::DICTIONARY) {
			if let Some(v) = d.get(name) {
				return V(v);
			}
		}
		if let Ok(obj) = self.strict::<Gd<Object>>(VariantType::OBJECT) {
			return V(obj.get(&sn(name)));
		}
		V::nil()
	}

	/// GDScript property write: `x.foo = v`. Returns the (possibly rebuilt)
	/// value so callers can store it back for value types.
	pub fn set_prop(&self, name: &str, value: V) -> V {
		if let Ok(mut obj) = self.strict::<Gd<Object>>(VariantType::OBJECT) {
			obj.set(&sn(name), &value.0);
			return self.clone();
		}
		if self.0.get_type() == VariantType::DICTIONARY {
			// Mutate in place: GDScript dictionaries are shared, and
			// callers may not store the returned value back into the
			// container the dictionary came from.
			let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
				self.0.call(&sn("set"), &[V::from(name).0, value.0.clone()]);
			}));
			return self.clone();
		}
		// Value types: rebuild with the component replaced.
		match name {
			"x" | "y" | "z" => {
				if let Ok(mut v) = self.strict::<Vector3>(VariantType::VECTOR3) {
					match name { "x" => v.x = value.to_f64() as f32, "y" => v.y = value.to_f64() as f32, _ => v.z = value.to_f64() as f32 }
					return V::from(v);
				}
				if let Ok(mut v) = self.strict::<Vector2>(VariantType::VECTOR2) {
					match name { "x" => v.x = value.to_f64() as f32, _ => v.y = value.to_f64() as f32 }
					return V::from(v);
				}
			}
			"r" | "g" | "b" | "a" => {
				if let Ok(mut c) = self.strict::<Color>(VariantType::COLOR) {
					match name { "r" => c.r = value.to_f64() as f32, "g" => c.g = value.to_f64() as f32, "b" => c.b = value.to_f64() as f32, _ => c.a = value.to_f64() as f32 }
					return V::from(c);
				}
			}
			"origin" => {
				if let Ok(mut t) = self.strict::<Transform3D>(VariantType::TRANSFORM3D) {
					if let Ok(o) = value.strict::<Vector3>(VariantType::VECTOR3) {
						t.origin = o;
					}
					return V::from(t);
				}
			}
			"basis" => {
				if let Ok(mut t) = self.strict::<Transform3D>(VariantType::TRANSFORM3D) {
					if let Ok(b) = value.strict::<Basis>(VariantType::BASIS) {
						t.basis = b;
					}
					return V::from(t);
				}
			}
			_ => {}
		}
		self.clone()
	}

	/// GDScript index read: `x[i]`.
	#[inline]
	fn is_packed_array(&self) -> bool {
		matches!(
			self.0.get_type(),
			VariantType::PACKED_BYTE_ARRAY
				| VariantType::PACKED_INT32_ARRAY
				| VariantType::PACKED_INT64_ARRAY
				| VariantType::PACKED_FLOAT32_ARRAY
				| VariantType::PACKED_FLOAT64_ARRAY
				| VariantType::PACKED_STRING_ARRAY
				| VariantType::PACKED_VECTOR2_ARRAY
				| VariantType::PACKED_VECTOR3_ARRAY
				| VariantType::PACKED_COLOR_ARRAY
				| VariantType::PACKED_VECTOR4_ARRAY
		)
	}

	pub fn idx(&self, index: V) -> V {
		let t = self.0.get_type();
		if t == VariantType::DICTIONARY {
			if let Ok(d) = self.strict::<VarDictionary>(VariantType::DICTIONARY) {
				return d.get(&index.0).map(V).unwrap_or_else(V::nil);
			}
			return V::nil();
		}
		if t == VariantType::ARRAY || self.is_packed_array() {
			// Variant get() preserves typed-array elements (converting to
			// Array<Variant> would nil them) and works for packed arrays
			// where typed conversion yields len 0 on this runtime.
			let mut i = index.to_i64();
			let n = self.len_i64();
			if i < 0 {
				i += n;
			}
			if i < 0 || i >= n {
				return V::nil();
			}
			let this = self.0.clone();
			return match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
				this.call(&sn("get"), &[V::from(i).0])
			})) {
				Ok(v) => V(v),
				Err(_) => V::nil(),
			};
		}
		if t == VariantType::STRING {
			if let Ok(s) = self.strict::<GString>(VariantType::STRING) {
				let i = index.to_i64();
				let text = s.to_string();
				let count = text.chars().count() as i64;
				let i = if i < 0 { count + i } else { i };
				if i >= 0 && i < count {
					if let Some(c) = text.chars().nth(i as usize) {
						return V::from(c.to_string());
					}
				}
			}
			return V::nil();
		}
		V::nil()
	}

	/// GDScript index write: `x[i] = v`. Returns rebuilt value for containers
	/// that are copied by value in Rust bindings.
	pub fn set_idx(&self, index: V, value: V) -> V {
		let t = self.0.get_type();
		if t == VariantType::DICTIONARY {
			let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
				self.0.call(&sn("set"), &[index.0.clone(), value.0.clone()]);
			}));
			return self.clone();
		}
		if t == VariantType::ARRAY || self.is_packed_array() {
			// Variant set() mutates the shared array/packed data.
			let mut i = index.to_i64();
			let n = self.len_i64();
			if i < 0 {
				i += n;
			}
			if i < 0 || i >= n {
				return self.clone();
			}
			let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
				self.0.call(&sn("set"), &[V::from(i).0, value.0.clone()]);
			}));
			return self.clone();
		}
		// Value types: x[i] = v rebuilds the value (Vector3/2/4, Color).
		let i = index.to_i64();
		if let Ok(mut v) = self.strict::<Vector3>(VariantType::VECTOR3) {
			match i { 0 => v.x = value.to_f64() as f32, 1 => v.y = value.to_f64() as f32, 2 => v.z = value.to_f64() as f32, _ => {} }
			return V::from(v);
		}
		if let Ok(mut v) = self.strict::<Vector2>(VariantType::VECTOR2) {
			match i { 0 => v.x = value.to_f64() as f32, 1 => v.y = value.to_f64() as f32, _ => {} }
			return V::from(v);
		}
		if let Ok(mut v) = self.strict::<Vector4>(VariantType::VECTOR4) {
			match i { 0 => v.x = value.to_f64() as f32, 1 => v.y = value.to_f64() as f32, 2 => v.z = value.to_f64() as f32, 3 => v.w = value.to_f64() as f32, _ => {} }
			return V::from(v);
		}
		if let Ok(mut c) = self.strict::<Color>(VariantType::COLOR) {
			match i { 0 => c.r = value.to_f64() as f32, 1 => c.g = value.to_f64() as f32, 2 => c.b = value.to_f64() as f32, 3 => c.a = value.to_f64() as f32, _ => {} }
			return V::from(c);
		}
		self.clone()
	}

	/// Length of an Array/packed array without the full callm path.
	pub fn len_i64(&self) -> i64 {
		if self.0.get_type() == VariantType::ARRAY {
			if let Ok(a) = self.strict::<Array<Variant>>(VariantType::ARRAY) {
				return a.len() as i64;
			}
		}
		// Packed arrays: typed conversion yields len 0 on this runtime,
		// so ask the variant directly.
		let this = self.0.clone();
		match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| this.call(&sn("size"), &[]))) {
			Ok(v) => V(v).to_i64(),
			Err(_) => 0,
		}
	}

	pub fn iter(&self) -> GdIterImpl {
		let t = self.0.get_type();
		if t == VariantType::INT {
			let n = self.to_i64();
			if n > 0 && n < 10_000_000 {
				return GdIterImpl::Range(0..n);
			}
			return GdIterImpl::Empty;
		}
		if t == VariantType::DICTIONARY {
			if let Ok(d) = self.strict::<VarDictionary>(VariantType::DICTIONARY) {
				let keys = d.keys_array();
				let out: Vec<V> = keys.iter_shared().map(V).collect();
				return GdIterImpl::Vec(out.into_iter());
			}
			return GdIterImpl::Empty;
		}
		if t == VariantType::STRING {
			if let Ok(s) = self.strict::<GString>(VariantType::STRING) {
				let out: Vec<V> = s.to_string().chars().map(|c| V::from(c.to_string())).collect();
				return GdIterImpl::Vec(out.into_iter());
			}
			return GdIterImpl::Empty;
		}
		if t == VariantType::ARRAY || self.is_packed_array() {
			let n = self.callm("size", vec![]).to_i64();
			if n > 0 && n < 10_000_000 {
				return GdIterImpl::Index { v: self.clone(), i: 0, n };
			}
			return GdIterImpl::Empty;
		}
		GdIterImpl::Empty
	}

	pub fn array(items: Vec<V>) -> V {
		let mut a = Array::<Variant>::new();
		for it in items {
			a.push(&it.0);
		}
		V(a.to_variant())
	}

	pub fn new_class(class: &str) -> V {
		let v = ClassDb::singleton().instantiate(&sn(class));
		V(v)
	}

	pub fn singleton(class: &str) -> V {
		// Engine singletons are Objects registered by name.
		let obj = godot::classes::Engine::singleton().get_singleton(&sn(class));
		match obj {
			Some(o) => V(o.to_variant()),
			None => V::nil(),
		}
	}
}

impl Default for V {
	fn default() -> Self {
		V::nil()
	}
}

impl std::fmt::Display for V {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.0.stringify())
	}
}

// --- conversions -----------------------------------------------------------
macro_rules! from_impl {
	($($t:ty),*) => {$(
		impl From<$t> for V {
			fn from(v: $t) -> Self {
				V(v.to_variant())
			}
		}
	)*};
}
from_impl!(bool, i8, i16, i32, i64, u8, u16, u32, f32, f64,
	GString, StringName, NodePath, Vector2, Vector2i, Vector3, Vector3i,
	Vector4, Vector4i, Color, Rect2, Rect2i, Transform2D, Transform3D,
	Basis, Quaternion, Aabb, Plane, VarDictionary, Callable, Rid,
	PackedByteArray, PackedInt32Array, PackedInt64Array, PackedFloat32Array,
	PackedFloat64Array, PackedStringArray, PackedVector2Array,
	PackedVector3Array, PackedColorArray, PackedVector4Array);

impl From<u64> for V { fn from(v: u64) -> Self { V((v as i64).to_variant()) } }
impl From<usize> for V { fn from(v: usize) -> Self { V((v as i64).to_variant()) } }
impl From<&V> for V {
	fn from(v: &V) -> Self {
		v.clone()
	}
}
impl From<Variant> for V {
	fn from(v: Variant) -> Self {
		V(v)
	}
}
impl From<&Variant> for V {
	fn from(v: &Variant) -> Self {
		V(v.clone())
	}
}
impl From<&str> for V {
	fn from(v: &str) -> Self {
		V(GString::from(v).to_variant())
	}
}
impl From<String> for V {
	fn from(v: String) -> Self {
		V(GString::from(&v).to_variant())
	}
}
impl From<&String> for V {
	fn from(v: &String) -> Self {
		V(GString::from(v).to_variant())
	}
}
impl From<Vec<V>> for V {
	fn from(v: Vec<V>) -> Self {
		V::array(v)
	}
}
impl<T: GodotClass> From<Gd<T>> for V {
	fn from(v: Gd<T>) -> Self {
		V(v.to_variant())
	}
}
impl<T: GodotClass> From<Option<Gd<T>>> for V {
	fn from(v: Option<Gd<T>>) -> Self {
		match v {
			Some(o) => V(o.to_variant()),
			None => V::nil(),
		}
	}
}
impl From<()> for V {
	fn from(_: ()) -> Self {
		V::nil()
	}
}

// --- operators -------------------------------------------------------------
macro_rules! binop {
	($trait:ident, $method:ident, $op:expr) => {
		impl $trait<V> for V {
			type Output = V;
			fn $method(self, rhs: V) -> V {
				self.eval(&rhs, $op)
			}
		}
		impl $trait<&V> for V {
			type Output = V;
			fn $method(self, rhs: &V) -> V {
				self.eval(rhs, $op)
			}
		}
		impl $trait<V> for &V {
			type Output = V;
			fn $method(self, rhs: V) -> V {
				self.eval(&rhs, $op)
			}
		}
	};
}
binop!(Add, add, VariantOperator::ADD);
binop!(Sub, sub, VariantOperator::SUBTRACT);
binop!(Mul, mul, VariantOperator::MULTIPLY);
binop!(Div, div, VariantOperator::DIVIDE);
binop!(Rem, rem, VariantOperator::MODULO);

macro_rules! binop_prim {
	($($t:ty),*) => {$(
		impl Add<$t> for V { type Output = V; fn add(self, rhs: $t) -> V { self.eval(&V::from(rhs), VariantOperator::ADD) } }
		impl Sub<$t> for V { type Output = V; fn sub(self, rhs: $t) -> V { self.eval(&V::from(rhs), VariantOperator::SUBTRACT) } }
		impl Mul<$t> for V { type Output = V; fn mul(self, rhs: $t) -> V { self.eval(&V::from(rhs), VariantOperator::MULTIPLY) } }
		impl Div<$t> for V { type Output = V; fn div(self, rhs: $t) -> V { self.eval(&V::from(rhs), VariantOperator::DIVIDE) } }
		impl Rem<$t> for V { type Output = V; fn rem(self, rhs: $t) -> V { self.eval(&V::from(rhs), VariantOperator::MODULO) } }
		impl Add<V> for $t { type Output = V; fn add(self, rhs: V) -> V { V::from(self).eval(&rhs, VariantOperator::ADD) } }
		impl Sub<V> for $t { type Output = V; fn sub(self, rhs: V) -> V { V::from(self).eval(&rhs, VariantOperator::SUBTRACT) } }
		impl Mul<V> for $t { type Output = V; fn mul(self, rhs: V) -> V { V::from(self).eval(&rhs, VariantOperator::MULTIPLY) } }
		impl Div<V> for $t { type Output = V; fn div(self, rhs: V) -> V { V::from(self).eval(&rhs, VariantOperator::DIVIDE) } }
		impl Rem<V> for $t { type Output = V; fn rem(self, rhs: V) -> V { V::from(self).eval(&rhs, VariantOperator::MODULO) } }
	)*};
}
binop_prim!(i64, i32, usize, f64, f32, bool, &str, String, GString, Vector2, Vector3, Color);

macro_rules! assign_op {
	($trait:ident, $method:ident, $op:expr) => {
		impl $trait<V> for V {
			fn $method(&mut self, rhs: V) {
				*self = self.eval(&rhs, $op);
			}
		}
		impl $trait<i64> for V { fn $method(&mut self, rhs: i64) { *self = self.eval(&V::from(rhs), $op); } }
		impl $trait<f64> for V { fn $method(&mut self, rhs: f64) { *self = self.eval(&V::from(rhs), $op); } }
		impl $trait<&str> for V { fn $method(&mut self, rhs: &str) { *self = self.eval(&V::from(rhs), $op); } }
	};
}
assign_op!(AddAssign, add_assign, VariantOperator::ADD);
assign_op!(SubAssign, sub_assign, VariantOperator::SUBTRACT);
assign_op!(MulAssign, mul_assign, VariantOperator::MULTIPLY);
assign_op!(DivAssign, div_assign, VariantOperator::DIVIDE);
assign_op!(RemAssign, rem_assign, VariantOperator::MODULO);

impl Neg for V {
	type Output = V;
	fn neg(self) -> V {
		self.eval(&V::nil(), VariantOperator::NEGATE)
	}
}
impl Neg for &V {
	type Output = V;
	fn neg(self) -> V {
		self.eval(&V::nil(), VariantOperator::NEGATE)
	}
}
impl Not for V {
	type Output = bool;
	fn not(self) -> bool {
		!self.truthy()
	}
}
impl Not for &V {
	type Output = bool;
	fn not(self) -> bool {
		!self.truthy()
	}
}

impl PartialEq for V {
	fn eq(&self, rhs: &V) -> bool {
		self.eval_bool(rhs, VariantOperator::EQUAL)
	}
}
impl PartialOrd for V {
	fn partial_cmp(&self, rhs: &V) -> Option<std::cmp::Ordering> {
		if self.eval_bool(rhs, VariantOperator::LESS) {
			Some(std::cmp::Ordering::Less)
		} else if self.eval_bool(rhs, VariantOperator::GREATER) {
			Some(std::cmp::Ordering::Greater)
		} else {
			Some(std::cmp::Ordering::Equal)
		}
	}
}
macro_rules! cmp_prim {
	($($t:ty),*) => {$(
		impl PartialEq<$t> for V {
			fn eq(&self, rhs: &$t) -> bool {
				self.eval_bool(&V::from(rhs.clone()), VariantOperator::EQUAL)
			}
		}
		impl PartialOrd<$t> for V {
			fn partial_cmp(&self, rhs: &$t) -> Option<std::cmp::Ordering> {
				let r = V::from(rhs.clone());
				if self.eval_bool(&r, VariantOperator::LESS) {
					Some(std::cmp::Ordering::Less)
				} else if self.eval_bool(&r, VariantOperator::GREATER) {
					Some(std::cmp::Ordering::Greater)
				} else {
					Some(std::cmp::Ordering::Equal)
				}
			}
		}
	)*};
}
cmp_prim!(i64, i32, usize, f64, f32, bool, String, GString, Vector2, Vector3, Color);
impl PartialEq<&str> for V {
	fn eq(&self, rhs: &&str) -> bool {
		self.eval_bool(&V::from(*rhs), VariantOperator::EQUAL)
	}
}
impl PartialOrd<&str> for V {
	fn partial_cmp(&self, rhs: &&str) -> Option<std::cmp::Ordering> {
		let r = V::from(*rhs);
		if self.eval_bool(&r, VariantOperator::LESS) {
			Some(std::cmp::Ordering::Less)
		} else if self.eval_bool(&r, VariantOperator::GREATER) {
			Some(std::cmp::Ordering::Greater)
		} else {
			Some(std::cmp::Ordering::Equal)
		}
	}
}

// --- truthiness / iteration helpers ----------------------------------------
pub trait GdTruthy {
	fn gd_truthy(&self) -> bool;
}
impl GdTruthy for V {
	fn gd_truthy(&self) -> bool {
		self.truthy()
	}
}
impl GdTruthy for bool {
	fn gd_truthy(&self) -> bool {
		*self
	}
}
impl GdTruthy for i64 {
	fn gd_truthy(&self) -> bool {
		*self != 0
	}
}
impl GdTruthy for f64 {
	fn gd_truthy(&self) -> bool {
		*self != 0.0
	}
}
impl<T> GdTruthy for Option<T> {
	fn gd_truthy(&self) -> bool {
		self.is_some()
	}
}
impl GdTruthy for String {
	fn gd_truthy(&self) -> bool {
		!self.is_empty()
	}
}
impl GdTruthy for &str {
	fn gd_truthy(&self) -> bool {
		!self.is_empty()
	}
}
pub fn gd_truthy<T: GdTruthy>(v: T) -> bool {
	v.gd_truthy()
}

/// Lazy iterator over GDScript values. The previous implementation
/// materialised a Vec<V> for every loop, including per-sample audio
/// loops with tens of thousands of iterations.
pub enum GdIterImpl {
	Empty,
	Range(std::ops::Range<i64>),
	RangeIncl(std::ops::RangeInclusive<i64>),
	Step { cur: i64, end: i64, step: i64 },
	Vec(std::vec::IntoIter<V>),
	Index { v: V, i: i64, n: i64 },
}
impl Iterator for GdIterImpl {
	type Item = V;
	fn next(&mut self) -> Option<V> {
		match self {
			GdIterImpl::Empty => None,
			GdIterImpl::Range(r) => r.next().map(V::from),
			GdIterImpl::RangeIncl(r) => r.next().map(V::from),
			GdIterImpl::Step { cur, end, step } => {
				if (*step > 0 && *cur < *end) || (*step < 0 && *cur > *end) {
					let v = *cur;
					*cur += *step;
					Some(V::from(v))
				} else {
					None
				}
			}
			GdIterImpl::Vec(it) => it.next(),
			GdIterImpl::Index { v, i, n } => {
				if *i < *n {
					let out = v.idx(V::from(*i));
					*i += 1;
					Some(out)
				} else {
					None
				}
			}
		}
	}
}

pub trait GdIter {
	fn gd_iter(self) -> GdIterImpl;
}
impl GdIter for V {
	fn gd_iter(self) -> GdIterImpl {
		self.iter()
	}
}
impl GdIter for std::ops::Range<i64> {
	fn gd_iter(self) -> GdIterImpl {
		GdIterImpl::Range(self)
	}
}
impl GdIter for std::ops::RangeInclusive<i64> {
	fn gd_iter(self) -> GdIterImpl {
		GdIterImpl::RangeIncl(self)
	}
}
impl GdIter for Vec<V> {
	fn gd_iter(self) -> GdIterImpl {
		GdIterImpl::Vec(self.into_iter())
	}
}
pub fn gd_iter<T: GdIter>(v: T) -> GdIterImpl {
	v.gd_iter()
}

/// GDScript `x in y`.
pub fn gd_in(item: V, container: V) -> bool {
	if let Ok(d) = container.strict::<VarDictionary>(VariantType::DICTIONARY) {
		return d.contains_key(&item.0);
	}
	if let Ok(a) = container.strict::<Array<Variant>>(VariantType::ARRAY) {
		return a.iter_shared().any(|e| V(e) == item);
	}
	if let Ok(s) = container.strict::<GString>(VariantType::STRING) {
		return s.to_string().contains(&item.to_gstring().to_string());
	}
	container.callm("has", vec![item]).truthy()
}

/// GDScript dictionary literal `{k: v, ...}`.
pub fn gd_dict(items: Vec<(V, V)>) -> V {
	let mut d = VarDictionary::new();
	for (k, v) in items {
		d.set(&k.0, &v.0);
	}
	V(d.to_variant())
}

/// GDScript `x is T`.
pub fn is_type(v: &V, class: &str) -> bool {
	// Builtin types by VariantType name.
	let t = format!("{:?}", v.0.get_type());
	if t.eq_ignore_ascii_case(class) {
		return true;
	}
	if let Ok(obj) = v.strict::<Gd<Object>>(VariantType::OBJECT) {
		return obj.is_class(class);
	}
	false
}

/// GDScript `a ** b`.
pub fn gd_pow(a: V, b: V) -> V {
	V::from(a.to_f64().powf(b.to_f64()))
}

/// GDScript `arr[a:b]`.
pub fn gd_slice(arr: V, from: V, to: V) -> V {
	arr.callm("slice", vec![from, to])
}

// --- GDScript global functions (all take/return V) --------------------------
pub fn float(x: V) -> V { V::from(x.to_f64()) }
pub fn int(x: V) -> V { V::from(x.to_i64()) }
pub fn bool_(x: V) -> V { V::from(x.truthy()) }
pub fn str_(x: V) -> V { V::from(x.to_gstring()) }
pub fn len(x: V) -> V { x.callm("size", vec![]) }
pub fn print(args: Vec<V>) -> V {
	let s: Vec<String> = args.iter().map(|a| a.to_gstring().to_string()).collect();
	godot::global::print(&[s.join(" ").to_variant()]);
	V::nil()
}
pub fn gd_load(path: V) -> V {
	match godot::classes::ResourceLoader::singleton().load(&path.to_gstring().to_string()) {
		Some(r) => V(r.to_variant()),
		None => V::nil(),
	}
}
pub fn is_instance_valid(x: V) -> V {
	// Variant::object_id() panics on a freed object; the global utility
	// try_to::<Gd<Object>>() returns Err for a freed object instead.
	V::from(x.0.get_type() == VariantType::OBJECT && x.0.try_to::<Gd<Object>>().is_ok())
}
pub fn typeof_(x: V) -> V {
	let t = x.0.get_type();
	let n: i64 = if t == VariantType::NIL { 0 } else if t == VariantType::BOOL { 1 }
	else if t == VariantType::INT { 2 } else if t == VariantType::FLOAT { 3 }
	else if t == VariantType::STRING { 4 } else if t == VariantType::VECTOR2 { 5 }
	else if t == VariantType::VECTOR2I { 6 } else if t == VariantType::RECT2 { 7 }
	else if t == VariantType::RECT2I { 8 } else if t == VariantType::VECTOR3 { 9 }
	else if t == VariantType::VECTOR3I { 10 } else if t == VariantType::TRANSFORM2D { 11 }
	else if t == VariantType::VECTOR4 { 12 } else if t == VariantType::VECTOR4I { 13 }
	else if t == VariantType::PLANE { 14 } else if t == VariantType::QUATERNION { 15 }
	else if t == VariantType::AABB { 16 } else if t == VariantType::BASIS { 17 }
	else if t == VariantType::TRANSFORM3D { 18 } else if t == VariantType::PROJECTION { 19 }
	else if t == VariantType::COLOR { 20 } else if t == VariantType::STRING_NAME { 21 }
	else if t == VariantType::NODE_PATH { 22 } else if t == VariantType::RID { 23 }
	else if t == VariantType::OBJECT { 24 } else if t == VariantType::CALLABLE { 25 }
	else if t == VariantType::SIGNAL { 26 } else if t == VariantType::DICTIONARY { 27 }
	else if t == VariantType::ARRAY { 28 } else { 29 };
	V::from(n)
}

macro_rules! math1 {
	($name:ident, $f:expr) => {
		pub fn $name(x: V) -> V {
			let f: fn(f64) -> f64 = $f;
			V::from(f(x.to_f64()))
		}
	};
}
math1!(sin, f64::sin);
math1!(cos, f64::cos);
math1!(tan, f64::tan);
math1!(asin, f64::asin);
math1!(acos, f64::acos);
math1!(atan, f64::atan);
math1!(sinh, f64::sinh);
math1!(cosh, f64::cosh);
math1!(tanh, f64::tanh);
math1!(sqrt, f64::sqrt);
math1!(exp, f64::exp);
math1!(log, f64::ln);
math1!(absf, f64::abs);
math1!(floorf, f64::floor);
math1!(ceilf, f64::ceil);
math1!(roundf, f64::round);
math1!(signf, f64::signum);
pub fn abs(x: V) -> V { if x.0.get_type() == VariantType::INT { V::from(x.to_i64().abs()) } else { V::from(x.to_f64().abs()) } }
pub fn absi(x: V) -> V { V::from(x.to_i64().abs()) }
pub fn floor(x: V) -> V { V::from(x.to_f64().floor()) }
pub fn ceil(x: V) -> V { V::from(x.to_f64().ceil()) }
pub fn round(x: V) -> V { V::from(x.to_f64().round()) }
pub fn floori(x: V) -> V { V::from(x.to_f64().floor() as i64) }
pub fn ceili(x: V) -> V { V::from(x.to_f64().ceil() as i64) }
pub fn roundi(x: V) -> V { V::from(x.to_f64().round() as i64) }
pub fn sign(x: V) -> V { V::from(x.to_f64().signum()) }
pub fn signi(x: V) -> V { V::from(x.to_i64().signum()) }
pub fn deg_to_rad(x: V) -> V { V::from(x.to_f64().to_radians()) }
pub fn rad_to_deg(x: V) -> V { V::from(x.to_f64().to_degrees()) }
pub fn is_nan(x: V) -> V { V::from(x.to_f64().is_nan()) }
pub fn is_inf(x: V) -> V { V::from(x.to_f64().is_infinite()) }
pub fn is_zero_approx(x: V) -> V { V::from(x.to_f64().abs() < 1e-6) }

pub fn maxf(a: V, b: V) -> V { V::from(a.to_f64().max(b.to_f64())) }
pub fn minf(a: V, b: V) -> V { V::from(a.to_f64().min(b.to_f64())) }
pub fn maxi(a: V, b: V) -> V { V::from(a.to_i64().max(b.to_i64())) }
pub fn mini(a: V, b: V) -> V { V::from(a.to_i64().min(b.to_i64())) }
pub fn max(a: V, b: V) -> V { if a >= b { a } else { b } }
pub fn min(a: V, b: V) -> V { if a <= b { a } else { b } }
pub fn clampf(x: V, lo: V, hi: V) -> V { V::from(x.to_f64().clamp(lo.to_f64(), hi.to_f64())) }
pub fn clampi(x: V, lo: V, hi: V) -> V { V::from(x.to_i64().clamp(lo.to_i64(), hi.to_i64())) }
pub fn clamp(x: V, lo: V, hi: V) -> V { clampf(x, lo, hi) }
pub fn lerpf(a: V, b: V, t: V) -> V { V::from(a.to_f64() + (b.to_f64() - a.to_f64()) * t.to_f64()) }
pub fn lerp(a: V, b: V, t: V) -> V {
	// Works for float/Vector/Color through Variant arithmetic.
	a.clone() + (b - a) * t
}
pub fn lerp_angle(a: V, b: V, t: V) -> V {
	let d = (b.to_f64() - a.to_f64()).rem_euclid(std::f64::consts::TAU);
	let d = if d > std::f64::consts::PI { d - std::f64::consts::TAU } else { d };
	V::from(a.to_f64() + d * t.to_f64())
}
pub fn atan2(y: V, x: V) -> V { V::from(y.to_f64().atan2(x.to_f64())) }
pub fn pow(a: V, b: V) -> V { gd_pow(a, b) }
pub fn fmod(a: V, b: V) -> V { V::from(a.to_f64() % b.to_f64()) }
pub fn fposmod(a: V, b: V) -> V { V::from(a.to_f64().rem_euclid(b.to_f64())) }
pub fn posmod(a: V, b: V) -> V { V::from(a.to_i64().rem_euclid(b.to_i64())) }
pub fn snappedf(x: V, step: V) -> V { V::from((x.to_f64() / step.to_f64()).round() * step.to_f64()) }
pub fn snapped(x: V, step: V) -> V { snappedf(x, step) }
pub fn move_toward(a: V, b: V, delta: V) -> V {
	if a.0.get_type() == VariantType::VECTOR3 || a.0.get_type() == VariantType::VECTOR2 {
		return a.callm("move_toward", vec![b, delta]);
	}
	let (a, b, d) = (a.to_f64(), b.to_f64(), delta.to_f64());
	V::from(if (b - a).abs() <= d { b } else { a + (b - a).signum() * d })
}
pub fn smoothstep(from: V, to: V, x: V) -> V {
	let t = ((x.to_f64() - from.to_f64()) / (to.to_f64() - from.to_f64())).clamp(0.0, 1.0);
	V::from(t * t * (3.0 - 2.0 * t))
}
pub fn inverse_lerp(a: V, b: V, x: V) -> V { V::from((x.to_f64() - a.to_f64()) / (b.to_f64() - a.to_f64())) }
pub fn remap(x: V, a: V, b: V, c: V, d: V) -> V {
	V::from(c.to_f64() + (x.to_f64() - a.to_f64()) / (b.to_f64() - a.to_f64()) * (d.to_f64() - c.to_f64()))
}
pub fn wrapf(x: V, lo: V, hi: V) -> V {
	let r = hi.to_f64() - lo.to_f64();
	V::from(lo.to_f64() + (x.to_f64() - lo.to_f64()).rem_euclid(r))
}
pub fn wrapi(x: V, lo: V, hi: V) -> V {
	let r = hi.to_i64() - lo.to_i64();
	V::from(lo.to_i64() + (x.to_i64() - lo.to_i64()).rem_euclid(r))
}
pub fn wrap(x: V, lo: V, hi: V) -> V { wrapf(x, lo, hi) }
pub fn pingpong(x: V, len_: V) -> V {
	let l = len_.to_f64();
	let m = x.to_f64().rem_euclid(l * 2.0);
	V::from(if m > l { l * 2.0 - m } else { m })
}
pub fn is_equal_approx(a: V, b: V) -> V { V::from((a.to_f64() - b.to_f64()).abs() < 1e-6) }
pub fn randf() -> V { V::from(godot::global::randf() as f64) }
pub fn randi() -> V { V::from(godot::global::randi() as i64) }
pub fn randf_range(a: V, b: V) -> V { V::from(godot::global::randf_range(a.to_f64(), b.to_f64())) }
pub fn randi_range(a: V, b: V) -> V { V::from(godot::global::randi_range(a.to_i64(), b.to_i64())) }

impl V {
	pub fn class_const(class: &str, name: &str) -> V {
		if class == "@GlobalScope" {
			// ClassDB has no @GlobalScope constants; GDScript global
			// enums must be hardcoded (values verified on Godot 4.3).
			let v: i64 = match name {
				"HORIZONTAL_ALIGNMENT_LEFT" => 0,
				"HORIZONTAL_ALIGNMENT_CENTER" => 1,
				"VERTICAL_ALIGNMENT_CENTER" => 1,
				"TYPE_DICTIONARY" => 27,
				"MOUSE_BUTTON_LEFT" => 1,
				"MOUSE_BUTTON_RIGHT" => 2,
				"MOUSE_BUTTON_WHEEL_UP" => 4,
				"MOUSE_BUTTON_WHEEL_DOWN" => 5,
				"KEY_SPACE" => 32,
				"KEY_BRACKETLEFT" => 91,
				"KEY_BRACKETRIGHT" => 93,
				"KEY_ESCAPE" => 4194305,
				"KEY_TAB" => 4194306,
				"KEY_ENTER" => 4194309,
				"KEY_KP_ENTER" => 4194310,
				"KEY_LEFT" => 4194319,
				"KEY_UP" => 4194320,
				"KEY_RIGHT" => 4194321,
				"KEY_DOWN" => 4194322,
				"KEY_SHIFT" => 4194325,
				_ if name.starts_with("KEY_") && name.len() == 5 => {
					name.as_bytes()[4] as i64
				}
				_ => 0,
			};
			return V::from(v);
		}
		use std::cell::RefCell;
		use std::collections::HashMap;
		thread_local! {
			static CACHE: RefCell<HashMap<(String, String), i64>> = RefCell::new(HashMap::new());
		}
		let key = (class.to_string(), name.to_string());
		if let Some(v) = CACHE.with(|c| c.borrow().get(&key).copied()) {
			return V::from(v);
		}
		let v = ClassDb::singleton().class_get_integer_constant(&sn(class), &sn(name));
		CACHE.with(|c| c.borrow_mut().insert(key, v));
		V::from(v)
	}
	pub fn class_call(class: &str, method: &str, args: Vec<V>) -> V {
		// ClassDB.class_call_static (Godot 4.4+; runtime is 4.8).
		let argv: Vec<Variant> = args.into_iter().map(|a| a.0).collect();
		V(ClassDb::singleton().class_call_static(&sn(class), &sn(method), &argv))
	}
}

// --- scalar conversion helpers for typed constructors ----------------------
pub trait GdScalar {
	fn gd_f32(&self) -> f32;
	fn gd_f64(&self) -> f64;
	fn gd_i64(&self) -> i64;
	fn gd_i32(&self) -> i32;
	fn gd_bool(&self) -> bool;
}
macro_rules! scalar_impl {
	($($t:ty),*) => {$(
		impl GdScalar for $t {
			fn gd_f32(&self) -> f32 { *self as f32 }
			fn gd_f64(&self) -> f64 { *self as f64 }
			fn gd_i64(&self) -> i64 { *self as i64 }
			fn gd_i32(&self) -> i32 { *self as i32 }
			fn gd_bool(&self) -> bool { *self != 0 as $t }
		}
	)*};
}
scalar_impl!(i64, i32, usize, u64, f64, f32);
impl GdScalar for bool {
	fn gd_f32(&self) -> f32 { if *self { 1.0 } else { 0.0 } }
	fn gd_f64(&self) -> f64 { if *self { 1.0 } else { 0.0 } }
	fn gd_i64(&self) -> i64 { if *self { 1 } else { 0 } }
	fn gd_i32(&self) -> i32 { if *self { 1 } else { 0 } }
	fn gd_bool(&self) -> bool { *self }
}
impl GdScalar for V {
	fn gd_f32(&self) -> f32 { self.to_f64() as f32 }
	fn gd_f64(&self) -> f64 { self.to_f64() }
	fn gd_i64(&self) -> i64 { self.to_i64() }
	fn gd_i32(&self) -> i32 { self.to_i64() as i32 }
	fn gd_bool(&self) -> bool { self.truthy() }
}
pub fn gd_f32<T: GdScalar>(x: T) -> f32 { x.gd_f32() }
pub fn gd_f64<T: GdScalar>(x: T) -> f64 { x.gd_f64() }
pub fn gd_i64<T: GdScalar>(x: T) -> i64 { x.gd_i64() }
pub fn gd_i32<T: GdScalar>(x: T) -> i32 { x.gd_i32() }
pub fn gd_bool<T: GdScalar>(x: T) -> bool { x.gd_bool() }

/// GDScript string formatting `"...%s..." % [args]` / `% value`.
pub fn gd_format(fmt: V, args: V) -> V {
	let s = fmt.to_gstring().to_string();
	let vals: Vec<V> = args.iter().collect();
	let mut out = String::new();
	let mut chars = s.chars().peekable();
	let mut i = 0;
	while let Some(c) = chars.next() {
		if c == '%' {
			match chars.peek() {
				Some('%') => { chars.next(); out.push('%'); }
				Some(_) => {
					// consume conversion spec (flags/width/precision/type)
					let mut spec = String::new();
					while let Some(&n) = chars.peek() {
						spec.push(n);
						chars.next();
						if n.is_ascii_alphabetic() { break; }
					}
					if i < vals.len() {
						out.push_str(&vals[i].to_gstring().to_string());
						i += 1;
					}
				}
				None => out.push('%'),
			}
		} else {
			out.push(c);
		}
	}
	V::from(out)
}

/// GDScript `range(...)` as an iterable of V. The converter also emitted
/// gd_range for `for x in a + b` (array concatenation), which silently
/// iterated zero times; a single non-numeric argument is iterated as-is.
pub fn gd_range(args: Vec<V>) -> GdIterImpl {
	if args.len() == 1
		&& !matches!(args[0].0.get_type(), VariantType::INT | VariantType::FLOAT)
	{
		return args[0].iter();
	}
	let (start, end, step) = match args.len() {
		1 => (0i64, args[0].to_i64(), 1i64),
		2 => (args[0].to_i64(), args[1].to_i64(), 1),
		_ => (args[0].to_i64(), args[1].to_i64(), args[2].to_i64()),
	};
	GdIterImpl::Step { cur: start, end, step }
}

impl V {
	pub fn callable<F>(f: F) -> V
	where
		F: 'static + FnMut(&[&Variant]) -> Variant,
	{
		V(Callable::from_fn("gd_lambda", f).to_variant())
	}
}

impl BitOr<V> for V { type Output = V; fn bitor(self, rhs: V) -> V { V::from(self.truthy() || rhs.truthy()) } }
impl BitAnd<V> for V { type Output = V; fn bitand(self, rhs: V) -> V { V::from(self.truthy() && rhs.truthy()) } }
impl BitOr<bool> for V { type Output = V; fn bitor(self, rhs: bool) -> V { V::from(self.truthy() || rhs) } }
impl BitAnd<bool> for V { type Output = V; fn bitand(self, rhs: bool) -> V { V::from(self.truthy() && rhs) } }
impl BitOr<V> for bool { type Output = V; fn bitor(self, rhs: V) -> V { V::from(self || rhs.truthy()) } }
impl BitAnd<V> for bool { type Output = V; fn bitand(self, rhs: V) -> V { V::from(self && rhs.truthy()) } }

impl BitXor<V> for V { type Output = V; fn bitxor(self, rhs: V) -> V { V::from(self.to_i64() ^ rhs.to_i64()) } }

/// Native replacement for the per-vertex colour bake in `_merge_subtree`.
/// The generated loop wrote every vertex through Variant get/set (and a
/// dropped `else` made it run twice, the second pass overwriting the
/// multiply pass); on Android, where geometry merge is always on, that
/// was tens of seconds of blue sky. `ranges` entries are
/// [start, count, albedo, multiply_existing] as in main.gd.
pub fn bake_vertex_colors(colors: V, ranges: V, vcount: i64) -> V {
	let n = vcount.max(0) as usize;
	// PackedColorArray.resize() fills with Color(0,0,0,1); match that for
	// any vertex not covered by a range.
	let mut out: Vec<Color> = vec![Color::from_rgba(0.0, 0.0, 0.0, 1.0); n];
	for r in ranges.iter() {
		let start = r.idx(V::from(0)).to_i64();
		let count = r.idx(V::from(1)).to_i64();
		let albedo = r
			.idx(V::from(2))
			.strict::<Color>(VariantType::COLOR)
			.unwrap_or(Color::WHITE);
		let multiply = r.idx(V::from(3)).truthy();
		for i in start..start + count {
			if i < 0 || i as usize >= n {
				continue;
			}
			out[i as usize] = if multiply {
				let e = colors
					.idx(V::from(i))
					.strict::<Color>(VariantType::COLOR)
					.unwrap_or(Color::WHITE);
				Color::from_rgba(e.r * albedo.r, e.g * albedo.g, e.b * albedo.b, e.a * albedo.a)
			} else {
				albedo
			};
		}
	}
	V::from(PackedColorArray::from(out))
}
