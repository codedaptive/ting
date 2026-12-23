use super::{ContextReads, StoreContext};
use ::store::StoreError;

impl<S: ContextReads> StoreContext<'_, S> {
    pub fn keep<T: Default>(&self, read: Result<T, StoreError>) -> T {
        read.unwrap_or_else(|err| {
            if let Ok(mut slot) = self.error.lock() {
                slot.get_or_insert(err);
            }
            T::default()
        })
    }
}
