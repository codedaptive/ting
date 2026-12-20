use std::sync::{Mutex, MutexGuard};

use super::shadow_cache::{is_older, ShadowKey};
use crate::database::base::store_error::StoreError;

pub(in crate::database) struct KeyedMemo<T: Clone> {
    slot: Mutex<Option<(ShadowKey, T)>>,
}

impl<T: Clone> KeyedMemo<T> {
    pub(super) fn new() -> Self {
        Self { slot: Mutex::new(None) }
    }

    pub(super) fn clear(&self) {
        self.slot().take();
    }

    fn slot(&self) -> MutexGuard<'_, Option<(ShadowKey, T)>> {
        self.slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn get_or_build(
        &self,
        key: ShadowKey,
        build: impl FnOnce() -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        if let Some((_, value)) = self.slot().as_ref().filter(|(cached, _)| *cached == key) {
            return Ok(value.clone());
        }
        let built = build()?;
        let mut slot = self.slot();
        match &*slot {
            Some((cached, value)) if *cached == key => Ok(value.clone()),
            Some((cached, _)) if is_older(&key, cached) => Ok(built),
            _ => {
                *slot = Some((key, built.clone()));
                Ok(built)
            }
        }
    }
}
