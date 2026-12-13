//! The `blast` tool: what a diff's changed lines reach in the graph, and the handler that serves it. The
//! git diff source and the store adapter the handler reads through are tool-support's `queries_shared`.

pub mod blast;
pub mod focus;
pub mod handlers;
pub mod jin;
pub mod render;
#[cfg(test)]
mod test_support;
