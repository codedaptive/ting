//! Dart locals for reference resolution.

mod blank_dart_code;
mod dart_code_of;
mod dart_name_uses;
mod dart_prefixed_call_site;
mod file_scopes;
mod gate_dart_local;
mod is_dart_locally_bound;
mod name_column;

pub use dart_code_of::dart_code_of;
pub use dart_name_uses::dart_name_uses;
pub use dart_prefixed_call_site::dart_prefixed_call_site;
pub use gate_dart_local::gate_dart_local;
pub use is_dart_locally_bound::is_dart_locally_bound;
