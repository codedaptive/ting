//! Scala scope for reference resolution.

mod is_scala_extension_method;
mod scala_chain_admits;
mod scala_exact_name_filter;
mod scala_imported_supertypes;
mod scala_imports;
mod scala_imports_read;
mod scala_member_kinds;
mod scala_name_at;
mod scala_package_clauses;
mod scala_package_objects;
mod scala_receiver_name;
mod scala_shape;
mod scala_shape_read;
mod scala_site;
mod scala_site_admits;
mod scala_site_admits_bare;
mod scala_site_new;
mod scala_type_holder;

pub use scala_exact_name_filter::scala_exact_name_filter;
