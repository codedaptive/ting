use std::path::Path;
use std::sync::Arc;

use persistence_kit::{SqliteStorage, Storage};

use super::connection::Connection;
use super::open_connection::OpenConnection;

impl Connection {
    pub(in crate::database) fn open(storage: SqliteStorage, path: &Path) -> Connection {
        Connection {
            rows: storage.row_store(),
            storage: Arc::new(storage),
            open: OpenConnection::count(path),
        }
    }
}
