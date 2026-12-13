//! Collection types
//!
//! Currently, only [`HashMap`] is provided here. If you need other types, check [`alloc::collections`] instead

extern crate alloc;

pub mod hash_map;
pub use hash_map::HashMap;
