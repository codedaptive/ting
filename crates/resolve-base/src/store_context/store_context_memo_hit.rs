use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn memo_hit(&self, name: &'static str) {
        if let Ok(mut profile) = self.profile.lock() {
            profile.methods.entry(name).or_default().memo_hits += 1;
        }
    }
}
