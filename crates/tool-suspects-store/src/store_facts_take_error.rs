//! `StoreFacts::take_error`: the first read error the facts met.

use super::StoreFacts;
use graph_data::GraphError;

impl StoreFacts<'_> {
    /// The first kept read error, once; `None` after it is taken or when every read succeeded.
    pub fn take_error(&self) -> Option<GraphError> {
        self.error.borrow_mut().take()
    }
}
