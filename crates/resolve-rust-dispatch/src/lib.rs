//! Rust dispatch for reference resolution.

mod rust_method_owners;
mod rust_named_type_call;
mod rust_traits_method_call;
mod rust_type_method_fallback;
mod rust_typed_method_call;
mod rust_wrapper_method;

pub use rust_traits_method_call::rust_traits_method_call;
pub use rust_typed_method_call::rust_typed_method_call;
