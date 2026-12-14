//! Callbacks for reference resolution.

mod go_member_function_ref;
mod owner_type_call_edges;
mod resolve_function_ref;
mod swift_implicit_self_methods;
mod this_member_fn_ref;

pub use owner_type_call_edges::owner_type_call_edges;
pub use resolve_function_ref::resolve_function_ref;
pub use this_member_fn_ref::this_member_fn_ref;
