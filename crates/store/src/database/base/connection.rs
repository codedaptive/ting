use std::sync::Arc;

use persistence_kit::{RowStore, SqliteStorage};

use super::open_connection::OpenConnection;

pub(in crate::database) struct Connection {
    pub(in crate::database) storage: Arc<SqliteStorage>,
    pub(in crate::database) rows: Arc<dyn RowStore>,
    pub(in crate::database) open: Arc<OpenConnection>,
}
