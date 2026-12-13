//! Method on type for reference resolution.

mod methods_of;
mod resolve_method_on_pinned_type;
mod resolve_method_on_ruby_type;
mod resolve_method_on_type;
mod rust_inherent_methods;
mod supertype_names;

pub use methods_of::methods_of;
pub use resolve_method_on_pinned_type::resolve_method_on_pinned_type;
pub use resolve_method_on_ruby_type::resolve_method_on_ruby_type;
pub use resolve_method_on_type::resolve_method_on_type;
pub use supertype_names::supertype_names;
