use std::sync::Arc;

use super::connection::Connection;

impl Connection {
    pub(in crate::database) fn share(&self) -> Connection {
        Connection {
            storage: Arc::clone(&self.storage),
            rows: Arc::clone(&self.rows),
            open: Arc::clone(&self.open),
        }
    }
}
