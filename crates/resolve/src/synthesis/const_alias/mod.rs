//! The const-alias synthesis pass: a module-level value linked to the functions its initializer hands on (fork
//! 4fdda779 src/resolution/const-alias-synthesizer.ts).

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
pub(crate) use has_const_alias_shape::has_const_alias_shape;

#[cfg(test)]
mod alias_may_name_tests;
#[cfg(test)]
mod is_fn_kind_tests;
#[cfg(test)]
mod is_value_tests;
#[cfg(test)]
mod aliased_paths_tests;
#[cfg(test)]
mod has_const_alias_shape_tests;
#[cfg(test)]
mod initializer_of_tests;

mod alias_links;
mod const_alias_reach;
pub(crate) use const_alias_reach::const_alias_reach;
#[cfg(test)]
mod const_alias_reach_tests;
