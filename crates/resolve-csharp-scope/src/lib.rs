//! Csharp scope for reference resolution.

mod csharp_ancestor_names;
mod csharp_declaration_source;
mod csharp_declared_arity;
mod csharp_global_usings;
mod csharp_namespace_scope_of;
mod csharp_parent_dir;
mod csharp_past_attributes;
mod csharp_project_file_usings;
mod csharp_project_files;
mod csharp_project_usings;
mod csharp_static_usings;
mod csharp_supertypes_of;
mod csharp_type_arity_fits;
mod csharp_written_arity;
mod is_csharp_member_in_scope;
mod is_csharp_member_kind;
mod is_static_word;
mod remember;
mod split_base_list;

pub use csharp_ancestor_names::csharp_ancestor_names;
pub use csharp_declaration_source::csharp_declaration_source;
pub use csharp_namespace_scope_of::csharp_namespace_scope_of;
pub use csharp_past_attributes::csharp_past_attributes;
pub use csharp_type_arity_fits::csharp_type_arity_fits;
pub use is_csharp_member_in_scope::is_csharp_member_in_scope;
pub use is_csharp_member_kind::is_csharp_type_kind;
pub use remember::remember;
