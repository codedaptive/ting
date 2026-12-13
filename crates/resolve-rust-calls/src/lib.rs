//! Rust calls for reference resolution.

mod is_rust_foreign_impl_callable;
mod is_rust_trait_callable;
mod rust_alias_impl_methods;
mod rust_derived_trait_method;
mod rust_derived_type_names;
mod rust_first_arg_is;
mod rust_has_body;
mod rust_methods_named;
mod rust_outside_type_call;
mod rust_owned_methods;
mod rust_pick_method;
mod rust_provided_method;
mod rust_specialized;
mod rust_through_wrapper;
mod rust_trait_impl_call;
mod rust_trait_implemented;
mod rust_trait_in_scope;
mod rust_trait_methods;
mod rust_trait_of;

pub use is_rust_foreign_impl_callable::is_rust_foreign_impl_callable;
pub use rust_alias_impl_methods::rust_alias_impl_methods;
pub use rust_derived_trait_method::rust_derived_trait_method;
pub use rust_methods_named::rust_methods_named;
pub use rust_outside_type_call::rust_outside_type_call;
pub use rust_owned_methods::rust_owned_methods;
pub use rust_pick_method::rust_pick_method;
pub use rust_provided_method::rust_provided_method;
pub use rust_specialized::rust_specialized;
pub use rust_through_wrapper::rust_through_wrapper;
pub use rust_trait_impl_call::rust_trait_impl_call;
pub use rust_trait_methods::rust_trait_methods;
pub use rust_trait_of::rust_trait_of;
