//! Reading the project's files from disk: `path_within_root`, the fork's `validatePathWithinRoot` on the read path,
//! the one containment check every tool that opens a project file goes through (the Go package reader, the node
//! tool's source reads).

pub mod path_within_root;
pub use path_within_root::path_within_root;
