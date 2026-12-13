//! Java scope for reference resolution.

mod is_java_type_kind;
mod java_exact_name_filter;
mod java_scope_names;
mod java_static_import_owners;
mod java_supertypes_of;

pub use java_exact_name_filter::java_exact_name_filter;
