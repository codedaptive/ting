use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovalFailure {
    pub path: PathBuf,
    pub kind: io::ErrorKind,
    pub message: String,
}

impl RemovalFailure {
    pub(super) fn at(path: &Path, error: &io::Error) -> Self {
        Self { path: path.to_path_buf(), kind: error.kind(), message: error.to_string() }
    }
}
