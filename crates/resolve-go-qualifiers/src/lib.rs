//! Go qualifiers for reference resolution.

mod find_go_package_member;
mod go_dot_imported_supertype;
mod go_ref_line;
mod go_ref_local_decl;
mod go_ref_qualification;
mod go_spells_bare;
mod go_written_qualifier;
mod is_go_bare_name;
mod is_go_external_qualified;
mod is_go_locally_bound;
mod is_go_qualifier_visible;
mod is_go_unknown_qualified;
mod is_in_go_qualifier_package;

pub use find_go_package_member::find_go_package_member;
pub use go_dot_imported_supertype::go_dot_imported_supertype;
pub use go_ref_local_decl::go_ref_local_decl;
pub use go_ref_qualification::go_ref_qualification;
pub use is_go_bare_name::is_go_bare_name;
pub use is_go_locally_bound::is_go_locally_bound;
pub use is_go_qualifier_visible::is_go_qualifier_visible;
pub use is_go_unknown_qualified::is_go_unknown_qualified;
