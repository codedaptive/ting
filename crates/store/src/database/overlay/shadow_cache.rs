use std::sync::{Arc, Mutex, MutexGuard};

use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

pub(in crate::database) type ShadowKey = (Vec<u64>, u64);

pub(in crate::database) struct ShadowCache {
    slot: Mutex<Option<(ShadowKey, Arc<ShadowedReads>)>>,
}

pub(super) fn is_older(cached: &ShadowKey, key: &ShadowKey) -> bool {
    (cached.1, &cached.0) < (key.1, &key.0)
}

impl ShadowCache {
    pub(in crate::database) fn new() -> Self {
        ShadowCache { slot: Mutex::new(None) }
    }

    fn slot(&self) -> MutexGuard<'_, Option<(ShadowKey, Arc<ShadowedReads>)>> {
        self.slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(in crate::database) fn clear(&self) {
        *self.slot() = None;
    }

    pub(in crate::database) fn hit(&self, key: &ShadowKey) -> Option<Arc<ShadowedReads>> {
        self.slot().as_ref().filter(|(cached, _)| cached == key).map(|(_, shadow)| Arc::clone(shadow))
    }

    pub(in crate::database) fn keep(&self, key: ShadowKey, shadow: Arc<ShadowedReads>) -> Arc<ShadowedReads> {
        let mut slot = self.slot();
        match &*slot {
            Some((cached, held)) if *cached == key => Arc::clone(held),
            Some((cached, _)) if is_older(&key, cached) => shadow,
            _ => {
                *slot = Some((key, Arc::clone(&shadow)));
                shadow
            }
        }
    }

    pub(in crate::database) fn get_or_build(
        &self,
        key: ShadowKey,
        build: impl FnOnce() -> Result<ShadowedReads, StoreError>,
    ) -> Result<Arc<ShadowedReads>, StoreError> {
        if let Some(shadow) = self.hit(&key) {
            return Ok(shadow);
        }
        let built = Arc::new(build()?);
        Ok(self.keep(key, built))
    }

    pub(in crate::database) fn key_of(&self, shadow: &Arc<ShadowedReads>) -> Option<ShadowKey> {
        self.slot().as_ref().filter(|(_, cached)| Arc::ptr_eq(cached, shadow)).map(|(key, _)| key.clone())
    }

    pub(in crate::database) fn take_if(&self, shadow: &Arc<ShadowedReads>) -> bool {
        let mut slot = self.slot();
        if !slot.as_ref().is_some_and(|(_, cached)| Arc::ptr_eq(cached, shadow)) {
            return false;
        }
        slot.take();
        true
    }
}
