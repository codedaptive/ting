//! Read supertype clauses and their reference positions.

mod extends_clause_links;
mod go_embedded_type_name;
mod inheritance_helpers;
mod inheritance_links;
mod supertype_name;
mod vbnet_supertype_links;
pub(crate) use extends_clause_links::extends_clause_links;
pub(crate) use go_embedded_type_name::go_embedded_type_name;
pub(crate) use inheritance_helpers::{first_of, kotlin_delegation, rust_trait_bound};
pub use inheritance_links::inheritance_links;
pub(crate) use supertype_name::supertype_name;
pub use vbnet_supertype_links::vbnet_supertype_links;
