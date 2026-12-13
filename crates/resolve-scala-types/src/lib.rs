//! Scala types for reference resolution.

mod scala_anonymous_bases;
mod scala_enclosing_types;
mod scala_local_binder;
mod scala_supertypes_of;
mod scala_type_kinds;

pub use scala_enclosing_types::scala_enclosing_types;
pub use scala_local_binder::scala_local_binder;
pub use scala_supertypes_of::scala_supertypes_of;
pub use scala_type_kinds::SCALA_TYPE_KINDS;
