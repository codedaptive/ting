//! Swift builtins for reference resolution.

mod is_swift_raw_value_type;
mod is_swift_std_method_name;
mod swift_raw_value_types;
mod swift_std_methods;

pub use is_swift_raw_value_type::is_swift_raw_value_type;
pub use is_swift_std_method_name::is_swift_std_method_name;
