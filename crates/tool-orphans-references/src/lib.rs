//! The tool of Xiu's B1 `references` (server spec rule 59): its definition, its answer read from one state
//! of the index, and the tool that serves it.

mod answer_references;
mod handle_references;
mod read_references;
mod references_definition;
mod references_tool;
mod references_tool_call;
pub use answer_references::answer_references;
pub use handle_references::handle_references;
pub use references_definition::references_definition;
pub use references_tool::ReferencesTool;

pub mod references;
