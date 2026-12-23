use std::time::Instant;

use super::{ContextReads, ReadCounts, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn add_counts(&self, name: &'static str, is_method: bool, began: Instant) {
        let nanos = began.elapsed().as_nanos();
        if let Ok(mut profile) = self.profile.lock() {
            let table = if is_method {
                &mut profile.methods
            } else {
                &mut profile.reads
            };
            let counts: &mut ReadCounts = table.entry(name).or_default();
            counts.calls += 1;
            counts.nanos += nanos;
        }
    }
}
