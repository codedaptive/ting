use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn note_name_miss(&self) {
        let Ok(mut memo) = self.memo.lock() else {
            return;
        };
        if memo.keep_names && memo.names.is_none() {
            memo.name_misses = memo.name_misses.saturating_add(1);
        }
    }
}
