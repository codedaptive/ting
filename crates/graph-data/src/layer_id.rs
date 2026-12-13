//! `LayerId`: which layer of the index a reader is reading.

use std::path::{Path, PathBuf};

/// A layer's identity, reported through `IndexLayer::layer_id`. A persistent layer uses its
/// database path. An in-memory graph supplies a path unique to that instance.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LayerId {
    path: PathBuf,
}

impl LayerId {
    /// Keep the supplied path as the layer's identity.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// The path that identifies this layer.
    pub fn path(&self) -> &Path {
        &self.path
    }
}
