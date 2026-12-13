//! Bind SQLite handles to graph-api while the store facade still serves native callers.
pub mod native;
#[doc(hidden)]
pub mod bridge;
mod forward;
