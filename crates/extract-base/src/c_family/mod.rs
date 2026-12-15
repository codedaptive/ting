//! Shared C-family masks and rewrites, including the Objective-C pipeline.

mod objc;
pub(crate) mod mask;
pub(crate) mod shared;
pub use objc::pre_parse_objc;

mod declarations;
mod c_include_import;
pub use declarations::{c_type_alias_kind, defining_declaration, is_const_declaration, unnamed_type_variable_name};
pub use c_include_import::c_include_import;
