use super::{ContextProfile, ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub fn profile(&self) -> ContextProfile {
        self.profile.lock().map(|p| p.clone()).unwrap_or_default()
    }
}
