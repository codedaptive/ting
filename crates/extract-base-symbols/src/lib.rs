//! Names, documentation, decorators and ownership of declarations.

#[macro_use]
extern crate kernel;

mod docstring_for;
mod extract_anonymous_class;
mod extract_callable;
mod extract_decorators;
mod extract_inheritance;
mod extract_instantiation;
mod extract_name;
mod extract_rust_impl_item;
mod filtered_docstring;
mod find_type_in_scope;
mod is_vbnet_constructor_shaped_array_creation;
mod rust_file_module_path;
mod rust_item_owner;
mod rust_scope_binding;
mod rust_type_binding;
mod rust_type_path;
mod rust_use_binding;
mod symbol_metadata;
pub use docstring_for::docstring_for;
pub use extract_anonymous_class::extract_anonymous_class;
pub use extract_callable::extract_callable;
pub use extract_decorators::extract_decorators;
pub use extract_inheritance::link_dart_types;
pub use extract_inheritance::{extract_inheritance, extract_inheritance_for};
pub use extract_instantiation::{extract_instantiation, is_instantiation};
pub use extract_name::extract_name;
pub use extract_rust_impl_item::extract_rust_impl_item;
pub use filtered_docstring::filtered_docstring;
pub(crate) use find_type_in_scope::find_type_in_scope;
pub use is_vbnet_constructor_shaped_array_creation::is_vbnet_constructor_shaped_array_creation;
pub(crate) use rust_file_module_path::rust_file_module_path;
pub use rust_item_owner::rust_item_owner;
pub(crate) use rust_scope_binding::rust_scope_binding;
pub(crate) use rust_type_binding::RustTypeBinding;
pub(crate) use rust_type_path::rust_type_path;
pub(crate) use rust_use_binding::rust_use_binding;
pub use symbol_metadata::symbol_metadata;
