//! `StoreError`: why a store call failed.

use std::path::PathBuf;

use persistence_kit::StorageError;

use crate::wsl::WslSharedIndexError;
use graph_data::{GraphError, LayerId};
use store_row::RowError;

/// A failed store call.
#[derive(Debug)]
pub enum StoreError {
    /// A graph supplied as a base rejected a request without exposing driver details.
    Graph(GraphError),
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
