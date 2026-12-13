//! Text, timestamps and paths in the forms the fork uses.

pub mod iso_utc;
pub mod js_number_string;
pub mod locale_compare;
pub mod posix_normalize;
pub mod utf16_prefix;
pub use iso_utc::iso_utc;
pub use js_number_string::js_number_string;
pub use locale_compare::locale_compare;
pub use posix_normalize::posix_normalize;
pub use utf16_prefix::utf16_prefix;
