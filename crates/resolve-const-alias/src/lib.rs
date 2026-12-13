//! Const alias for reference resolution.

mod alias_may_name;
mod alias_target;
mod aliased_paths;
mod const_alias_edges;
mod has_const_alias_shape;
mod initializer_of;
mod is_fn_kind;
mod is_value;

pub use alias_may_name::alias_may_name;
pub use const_alias_edges::const_alias_edges;
pub use has_const_alias_shape::has_const_alias_shape;
