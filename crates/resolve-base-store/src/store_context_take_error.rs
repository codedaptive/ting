//! `StoreContext::take_error`.

use super::StoreContext;
use ::store::StoreError;

impl StoreContext<'_> {
    /// The first store error a read met since the last call, if any; the reads that met it answered empty.
    pub fn take_error(&self) -> Option<StoreError> {
        self.error.lock().ok().and_then(|mut slot| slot.take())
    }
}

impl StoreContext<'_> {
    /// The read's value; on an error, the empty value, and the error kept unless an earlier one is. Crate-visible so
    /// the store driver's tests can put a store error in a context.
    pub fn keep<T: Default>(&self, read: Result<T, StoreError>) -> T {
        read.unwrap_or_else(|err| {
            if let Ok(mut slot) = self.error.lock() {
                slot.get_or_insert(err);
            }
            T::default()
        })
    }
}
