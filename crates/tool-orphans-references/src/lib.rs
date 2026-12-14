//! The tool of Xiu's B1 `references` (server spec rule 59): its definition, its answer read from one state
//! of the index, and the tool that serves it.

mod answer_references;
mod read_references;
mod references_definition;
pub use answer_references::answer_references;
pub use references_definition::references_definition;

pub mod references;
