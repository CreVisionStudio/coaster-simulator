//! Mechanically converted from GDScript; naming and mutability follow the
//! original source, so the corresponding lints are allowed crate-wide.
#![allow(
    unused_mut,
    unused_parens,
    unreachable_code,
    redundant_semicolons,
    unused_assignments,
    non_snake_case,
    unused_variables,
    unused_imports,
    dead_code
)]

use godot::prelude::*;

pub mod consts;
pub mod gd;
mod main_class;
mod methods_0;
mod methods_1;
mod methods_2;
mod methods_3;
mod methods_4;
mod methods_5;
mod native;

pub use consts::*;

struct CoasterRustExtension;

#[gdextension]
unsafe impl ExtensionLibrary for CoasterRustExtension {}
