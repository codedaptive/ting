use std::time::Instant;

use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn read<T>(&self, name: &'static str, read: impl FnOnce() -> T) -> T {
        let began = Instant::now();
        let value = read();
        self.add_counts(name, false, began);
        value
    }
}
