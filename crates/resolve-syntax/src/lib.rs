//! Syntax for reference resolution.

mod cached_bytes_regex;
mod is_js_space;
mod type_member_kinds;
mod type_reference_edge;

pub use cached_bytes_regex::cached_bytes_regex;
pub use is_js_space::is_js_space;
pub use type_member_kinds::TYPE_MEMBER_KINDS;
pub use type_reference_edge::type_reference_edge;
