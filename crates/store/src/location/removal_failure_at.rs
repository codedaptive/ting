use std::io;
use std::path::Path;

use super::RemovalFailure;

impl RemovalFailure {
    pub(super) fn at(path: &Path, error: &io::Error) -> Self {
        Self { path: path.to_path_buf(), kind: error.kind(), message: error.to_string() }
    }
}
