//! Read type references from declared types and signatures.

#[macro_use]
extern crate kernel;

mod emit_type_ref;
mod extract_csharp_primary_ctor_param_refs;
mod extract_csharp_type_refs;
mod extract_dart_alias_refs;
mod extract_dart_type_refs;
mod extract_go_struct_field_refs;
mod extract_go_type_refs;
mod extract_php_type_refs;
mod extract_type_annotations_for;
mod extract_type_refs_from_subtree_for;
mod walk_csharp_type_position;
mod walk_php_type_position;
pub use emit_type_ref::emit_type_ref;
pub use extract_csharp_primary_ctor_param_refs::extract_csharp_primary_ctor_param_refs;
pub(crate) use extract_csharp_type_refs::extract_csharp_type_refs;
pub use extract_dart_alias_refs::extract_dart_alias_refs;
pub(crate) use extract_dart_type_refs::extract_dart_type_refs;
pub use extract_go_struct_field_refs::extract_go_struct_field_refs;
pub use extract_go_type_refs::extract_go_type_refs;
pub(crate) use extract_php_type_refs::extract_php_type_refs;
pub use extract_type_annotations_for::extract_type_annotations_for;
pub use extract_type_refs_from_subtree_for::extract_type_refs_from_subtree_for;
pub(crate) use walk_csharp_type_position::walk_csharp_type_position;
pub(crate) use walk_php_type_position::walk_php_type_position;
