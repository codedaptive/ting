use std::sync::{Arc, PoisonError};

use super::BuilderService;

impl BuilderService {
    pub fn on_own_generation_build(&self, hook: Arc<dyn Fn(u64) -> bool + Send + Sync>) {
        *self.shared.own_generation_build.lock().unwrap_or_else(PoisonError::into_inner) = Some(hook);
    }
}
