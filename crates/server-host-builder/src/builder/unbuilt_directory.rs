//! An unbuilt directory's lifecycle guidance, as seen by the server.

use std::path::PathBuf;

/// A directory whose build failed, or which is too broad or sensitive to index automatically.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnbuiltDirectory {
    pub root: PathBuf,
    pub unsafe_reason: Option<String>,
}
