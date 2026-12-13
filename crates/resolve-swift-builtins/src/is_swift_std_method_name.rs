//! `is_swift_std_method_name`: is a name one of the stdlib's methods?

use crate::swift_std_methods::SWIFT_STD_METHODS;

/// Whether `name` is in `SWIFT_STD_METHODS`.
pub fn is_swift_std_method_name(name: &str) -> bool {
    SWIFT_STD_METHODS.contains(&name)
}
