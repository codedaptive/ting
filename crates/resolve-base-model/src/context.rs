//! The read interface the resolvers call.

pub mod file_lines;
mod resolution_context;
pub use file_lines::file_lines;
pub use resolution_context::ResolutionContext;
