//! Rust call shape for reference resolution.

mod is_rust_call_target;
mod rust_call_receiver_name;
mod rust_call_shape;
mod rust_call_shape_kind;
mod rust_chained_call_by_name;
mod rust_self_wrapper;
mod rust_tuple_receiver;

pub use is_rust_call_target::is_rust_call_target;
pub use rust_call_shape::rust_call_shape;
pub use rust_call_shape_kind::RustCallShapeKind;
pub use rust_chained_call_by_name::rust_chained_call_by_name;
pub use rust_self_wrapper::rust_self_wrapper;
