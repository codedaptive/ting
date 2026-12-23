use super::{ContextReads, StoreContext};
use ::store::StoreError;

impl<S: ContextReads> StoreContext<'_, S> {
    pub fn take_error(&self) -> Option<StoreError> {
        self.error.lock().ok().and_then(|mut slot| slot.take())
    }
}
