//! `StoreFacts::take_error`: the first read error the facts met.

use super::StoreFacts;
use store::StoreError;

impl StoreFacts<'_> {
    /// The first kept read error, once; `None` after it is taken or when every read succeeded.
    pub fn take_error(&self) -> Option<StoreError> {
        self.error.borrow_mut().take()
    }
}
