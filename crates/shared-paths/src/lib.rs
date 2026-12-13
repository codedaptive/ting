//! Resolve project paths and check which directories Ting can index.

pub mod canonical_path;
pub mod resolve_path;
pub mod sensitive_path;

pub use canonical_path::canonical_path;
pub use resolve_path::resolve_path;
