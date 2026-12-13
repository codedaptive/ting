//! The graph a resolver reads and the references it resolves.
pub mod context;
pub mod driver;
pub mod types;
#[cfg(feature = "test-support")]
pub mod test_support;
mod read_errors;
pub use read_errors::ReadErrors;

/// Shared checks for the read views used by resolution.
#[cfg(feature = "contracts")]
#[path = "../tests/checks/mod.rs"]
pub mod contract;
