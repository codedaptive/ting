//! Method owners for reference resolution.

mod declared_supertypes;
mod is_undeclared_type_name;

pub use declared_supertypes::declared_supertypes;
pub use is_undeclared_type_name::is_undeclared_type_name;
