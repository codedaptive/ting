//! The `blast` tool: what a diff's changed lines reach in the graph, and the handler that serves it. The
//! git diff source and the store adapter the handler reads through are tool-support's `queries_shared`.

pub use tool_blast_handler::{focus, handlers, jin};
pub use tool_blast_radius as blast;
pub use tool_blast_render as render;
