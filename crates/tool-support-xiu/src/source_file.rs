use crate::root_relative;
use std::path::PathBuf;
use tool_protocol::ProjectHandle;

/// A contained file with its canonical index key and the complete bytes used for the answer.
pub struct SourceFile {
    pub path: PathBuf,
    pub key: String,
    pub bytes: Vec<u8>,
}

impl SourceFile {
    /// Resolve both paths in the same source tree before reading the file, including oversized files.
    pub fn read(project: &dyn ProjectHandle, file: &str) -> Option<Self> {
        let sources = project.sources();
        let path = sources.path_within_root(project.root(), file)?;
        let root = sources.path_within_root(project.root(), ".")?;
        let key = root_relative(&root, &path)?;
        let bytes = sources.read_unbounded_source(&path).ok()?;
        Some(Self { path, key, bytes })
    }
}
