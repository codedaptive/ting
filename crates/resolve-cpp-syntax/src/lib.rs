//! Cpp syntax for reference resolution.

mod cpp_parent_scope;
mod cpp_scopes_within;
mod cpp_type_segments;
mod cpp_using;
mod cpp_using_kind;
mod cpp_usings_in;
mod is_cpp_identifier;
mod js_space_class;
mod split_cpp_arguments;
mod split_cpp_top_level;
mod strip_cpp_template_arguments;

pub use cpp_parent_scope::cpp_parent_scope;
pub use cpp_scopes_within::cpp_scopes_within;
pub use cpp_type_segments::cpp_type_segments;
pub use cpp_using::CppUsing;
pub use cpp_using_kind::CppUsingKind;
pub use cpp_usings_in::cpp_usings_in;
pub use js_space_class::JS_SPACE_CLASS;
pub use split_cpp_arguments::split_cpp_arguments;
pub use split_cpp_top_level::split_cpp_top_level;
pub use strip_cpp_template_arguments::strip_cpp_template_arguments;
