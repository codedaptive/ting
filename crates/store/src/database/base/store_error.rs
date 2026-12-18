//! `StoreError`: why a store call failed.

use std::fmt;
use std::path::PathBuf;

use persistence_kit::StorageError;

use crate::database::layered::LayerId;
use crate::row::RowError;
use crate::wsl::WslSharedIndexError;

/// A failed store call.
#[derive(Debug)]
pub enum StoreError {
    /// PersistenceKit or SQLite failed.
    Kit(StorageError),
    /// A row could not be converted to or from a shared type.
    Row(RowError),
    /// A SQLite I/O error on an index that Windows and WSL most likely share.
    Wsl(WslSharedIndexError),
    /// A reader was asked to open a file that does not exist. A reader never creates one.
    NoIndex {
        /// The path asked for.
        path: PathBuf,
    },
    /// The path is not valid UTF-8, which PersistenceKit's configuration requires.
    InvalidPath {
        /// The path asked for.
        path: PathBuf,
    },
    /// The index could not be read or decoded.
    Unreadable {
        /// The path asked for.
        path: PathBuf,
        /// The underlying failure's message.
        reason: String,
    },
    /// The file's recorded format version is not the one this Ting reads (0: no store version could be read:
    /// not a Ting index, or unreadable).
    SchemaVersion {
        /// The version recorded in the file.
        found: i32,
        /// `STORE_SCHEMA_VERSION`.
        expected: i32,
    },
    /// A write was asked of a store opened for reading.
    ReadOnly,
    /// `Store::open_reader` or `Store::open_writer` was asked to open an overlay, which opens only as a
    /// `LayeredStore` over its base.
    OverlayNeedsBase {
        /// The overlay's path.
        path: PathBuf,
    },
    /// A `LayeredStore` read found an overlay unpinned, or pinned to a base content revision other than the base's
    /// current one: the overlay was built over another base, so it answers nothing until it is rebuilt. In a stack
    /// the error names the layer that is behind and passes up unchanged through the layers above it: a behind middle
    /// layer is named with its base's new content revision; a behind top is named with the middle overlay's own
    /// content counter, not the bottom index's revision.
    StaleLayer {
        /// The overlay whose pin no longer matches, named by its database file.
        layer: LayerId,
        /// The base content revision the overlay is pinned to, or `None` when it has no pin.
        pinned: Option<u64>,
        /// The current content revision of the layer directly under `layer`.
        base: u64,
    },
    /// `LayeredStore::open` or `LayeredStore::open_reader` was asked to open a file that is not marked as an overlay.
    NotAnOverlay {
        /// The path asked for.
        path: PathBuf,
    },
    /// `LayeredStore::create` was asked to create an overlay at a path where a file already exists.
    LayerExists {
        /// The path asked for.
        path: PathBuf,
    },
    /// `MetadataWrites::set_metadata` on a `LayeredStore`, or on its `into_store` handle, was asked to write the
    /// overlay's pin, `BASE_CONTENT_REVISION_KEY`; a layered pin is set by `LayeredStore::create`, `write_batch_pinned`
    /// or `write_batch_with_metadata`, each in an overlay write transaction, so a `read_one_state` sees it move.
    PinBySetMetadata,
    /// A removal list (`finish_index_job_removing`, `clear_overlay_removing`) named a reserved key:
    /// the base pin, the indexed-at revision, the write count, the incomplete mark, the copied-in mark, the layer kind, the two
    /// revisions or the BM25 pending mark.
    ReservedMetadataKey {
        /// The reserved key named.
        key: String,
    },
    /// `finish_index_job_removing` named one key both to set and to remove.
    MetadataSetAndRemoved {
        /// The key named twice.
        key: String,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Kit(err) => write!(f, "index database: {err}"),
            StoreError::Row(err) => write!(f, "index row: {err}"),
            StoreError::Wsl(err) => write!(f, "{err}"),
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
