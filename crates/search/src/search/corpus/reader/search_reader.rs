//! `SearchReader`: the server's side of the search sidecar.

use std::path::PathBuf;
use std::sync::Arc;

use persistence_kit::{RowStore, SqliteStorage};

use super::reader_view::ReaderView;

pub struct SearchReader {
    pub(super) sidecar: PathBuf,
    pub(super) identity: (u64, u64),
    pub(super) _storage: SqliteStorage,
    pub(super) rows: Arc<dyn RowStore>,
    pub(super) view: Option<ReaderView>,
    pub(super) matched_stamp: Option<u64>,
}
