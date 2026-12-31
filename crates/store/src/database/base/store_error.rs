use std::fmt;
use std::path::PathBuf;

use persistence_kit::StorageError;

use crate::database::layered::LayerId;
use crate::row::RowError;
use crate::wsl::WslSharedIndexError;

#[derive(Debug)]
pub enum StoreError {
    Kit(StorageError),
    Row(RowError),
    Wsl(WslSharedIndexError),
    NotInRegistry { what: String },
    HeldByJob { graph_id: i64, job_id: i64 },
    RegistryUnsettled { tries: usize },
    RegistryReplaced { path: PathBuf },
    NoIndex {
        path: PathBuf,
    },
    InvalidPath {
        path: PathBuf,
    },
    Unreadable {
        path: PathBuf,
        reason: String,
    },
    SchemaVersion {
        found: i32,
        expected: i32,
    },
    NotCheckpointed { path: PathBuf },
    ReadOnly,
    OverlayNeedsBase {
        path: PathBuf,
    },
    StaleLayer {
        layer: LayerId,
        pinned: Option<u64>,
        base: u64,
    },
    NotAnOverlay {
        path: PathBuf,
    },
    LayerExists {
        path: PathBuf,
    },
    IncompatibleStore {
        path: PathBuf,
        expected: String,
        found: Option<String>,
    },
    PinBySetMetadata,
    ReservedMetadataKey {
        key: String,
    },
    MetadataSetAndRemoved {
        key: String,
    },
    Unsettled {
        tries: usize,
    },
    HideWithoutCause {
        key: String,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Kit(err) => write!(f, "index database: {err}"),
            StoreError::Row(err) => write!(f, "index row: {err}"),
            StoreError::Wsl(err) => write!(f, "{err}"),
            StoreError::NotInRegistry { what } => write!(f, "the graph registry records no {what}"),
            StoreError::HeldByJob { graph_id, job_id } => write!(f, "graph {graph_id} is held by job {job_id}"),
            StoreError::RegistryReplaced { path } => {
                write!(f, "the graph registry at {} was removed or replaced while open", path.display())
            }
            StoreError::RegistryUnsettled { tries } => {
                write!(f, "the graph registry changed during each of {tries} reads")
            }
            StoreError::NoIndex { path } => write!(f, "no index at {}", path.display()),
            StoreError::InvalidPath { path } => {
                write!(f, "index path is not valid UTF-8: {}", path.display())
            }
            StoreError::Unreadable { path, reason } => {
                write!(f, "cannot read the index at {}: {reason}", path.display())
            }
            StoreError::SchemaVersion { found: 0, expected } => write!(
                f,
                "index format version 0; this Ting reads version {expected} \
                 (0: no store version could be read: not a Ting index, or unreadable)"
            ),
            StoreError::SchemaVersion { found, expected } => {
                write!(f, "index format version {found}; this Ting reads version {expected}")
            }
            StoreError::NotCheckpointed { path } => {
                write!(f, "the write-ahead log of {} was not checkpointed", path.display())
            }
            StoreError::ReadOnly => write!(f, "the index was opened for reading; writes need the builder"),
            StoreError::OverlayNeedsBase { path } => {
                write!(f, "the index at {} is an overlay; it opens only over its base", path.display())
            }
            StoreError::StaleLayer { layer, pinned: Some(pinned), base } => write!(
                f,
                "the overlay at {} is pinned to base content revision {pinned}, but its base is at {base}; \
                 rebuild the overlay",
                layer.path().display()
            ),
            StoreError::StaleLayer { layer, pinned: None, base } => write!(
                f,
                "the overlay at {} is not pinned to a base content revision (its base is at {base}); \
                 rebuild the overlay",
                layer.path().display()
            ),
            StoreError::NotAnOverlay { path } => write!(f, "the index at {} is not an overlay", path.display()),
            StoreError::LayerExists { path } => {
                write!(f, "a file already exists at {}; an overlay is created only at a new path", path.display())
            }
            StoreError::IncompatibleStore { path, expected, found } => write!(
                f,
                "incompatible store at {}: named {expected}, records {}",
                path.display(),
                found.as_deref().unwrap_or("nothing")
            ),
            StoreError::PinBySetMetadata => write!(
                f,
                "the overlay's base pin is set by `create`, `write_batch_pinned` or `write_batch_with_metadata`; `set_metadata` does not write it"
            ),
            StoreError::ReservedMetadataKey { key } => {
                write!(f, "the metadata key `{key}` has its own writer; a removal list cannot name it")
            }
            StoreError::MetadataSetAndRemoved { key } => {
                write!(f, "the metadata key `{key}` is named both to set and to remove")
            }
            StoreError::Unsettled { tries } => {
                write!(f, "the index kept changing through {tries} reads; no answer from one state")
            }
            StoreError::HideWithoutCause { key } => write!(f, "a hide of {key} below the layer names no cause"),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StoreError::Kit(err) => Some(err),
            StoreError::Row(err) => Some(err),
            StoreError::Wsl(err) => Some(err),
            _ => None,
        }
    }
}
