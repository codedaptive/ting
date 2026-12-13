//! Cpp lookup for reference resolution.

mod cpp_declared;
mod cpp_declared_named;
mod cpp_lookup;
mod cpp_type_named;
mod declaration_node;
mod declared_in;
mod is_cpp_declared_type_ref;
mod lookup_segments;
mod member_of;
mod pick;
mod type_declarations;

pub use cpp_lookup::CppLookup;
pub use cpp_type_named::cpp_type_named;
pub use is_cpp_declared_type_ref::is_cpp_declared_type_ref;
