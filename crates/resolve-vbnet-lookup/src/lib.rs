//! Vbnet lookup for reference resolution.

mod vb_ancestor;
mod vb_ancestry;
mod vb_base_type_names_around;
mod vb_ends_with;
mod vb_hierarchy;
mod vb_import_aliases;
mod vb_module_member_in;
mod vb_owners_of;
mod vb_read_type_kinds;
mod vb_supertypes_of;
mod vb_type_parameters_of;
mod vb_types_in_namespace;
mod vb_types_named;
mod vb_types_named_at;
mod vb_unalias;

pub use vb_ancestor::VbAncestor;
pub use vb_ancestry::vb_ancestry;
pub use vb_hierarchy::vb_hierarchy;
pub use vb_module_member_in::vb_module_member_in;
pub use vb_owners_of::vb_owners_of;
pub use vb_read_type_kinds::VB_READ_TYPE_KINDS;
pub use vb_supertypes_of::vb_supertypes_of;
pub use vb_type_parameters_of::vb_type_parameters_of;
pub use vb_types_in_namespace::vb_types_in_namespace;
pub use vb_types_named::VbTypesNamed;
pub use vb_types_named_at::vb_types_named_at;
