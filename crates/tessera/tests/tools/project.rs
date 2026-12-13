//! Shared fixture for validation, which still includes this path.

#[path = "../../../tessera-tools/tests/tools/project.rs"]
mod fixture;
pub use fixture::*;
