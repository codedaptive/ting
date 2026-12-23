//! A method looked up on a known type (fork `resolveMethodOnType` and the context's `getSupertypes`).

mod methods_of;
mod resolve_method_on_pinned_type;
mod resolve_method_on_ruby_type;
mod resolve_method_on_type;
mod rust_inherent_methods;
mod supertype_names;
pub(crate) use methods_of::methods_of;
pub(crate) use resolve_method_on_pinned_type::resolve_method_on_pinned_type;
pub(crate) use resolve_method_on_ruby_type::resolve_method_on_ruby_type;
pub(crate) use resolve_method_on_type::{resolve_method_on_type, MAX_SUPERTYPE_DEPTH};
pub(crate) use supertype_names::supertype_names;
#[cfg(test)]
mod resolve_method_on_pinned_type_tests;
#[cfg(test)]
mod resolve_method_on_ruby_type_tests;
#[cfg(test)]
mod resolve_method_on_type_tests;
#[cfg(test)]
mod rust_inherent_methods_tests;
#[cfg(test)]
mod supertype_names_tests;
