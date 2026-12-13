//! The read interface the resolvers call, and its in-memory implementation.

pub mod file_lines;
mod memory_context;
mod memory_context_resolution;
mod resolution_context;
pub use file_lines::file_lines;
pub use memory_context::MemoryContext;
pub use resolution_context::ResolutionContext;
