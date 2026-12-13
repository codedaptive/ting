//! `LayerId`: which layer of the index a reader is reading.

use std::path::{Path, PathBuf};

/// One layer of the index, named by its database file. A layer reports it through `IndexLayer::layer_id`, so a
/// reader stacked over several layers can say which layer below it a value came from.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LayerId {
    path: PathBuf,
}

impl LayerId {
    /// The layer whose database file is at `path`.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// The layer's database file.
    pub fn path(&self) -> &Path {
        &self.path
    }
}
