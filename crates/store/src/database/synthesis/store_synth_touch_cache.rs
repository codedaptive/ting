use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

use super::read_synth_touch_cache::read_synth_touch_cache;
use super::SynthTouchCache;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    pub(super) fn synth_touch_cache(&self) -> Result<Arc<SynthTouchCache>, StoreError> {
        let generation = self.memo_generation.load(Ordering::SeqCst);
        let revision = self.content_revision()?;
        let memo = || self.synth_touch_memo.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((stamp, cache)) = &*memo() {
            if *stamp == revision {
                return Ok(Arc::clone(cache));
            }
        }
        let cache = Arc::new(read_synth_touch_cache(self.rows().as_ref())?);
        let mut entry = memo();
        if self.memo_generation.load(Ordering::SeqCst) == generation {
            *entry = Some((revision, Arc::clone(&cache)));
        }
        Ok(cache)
    }
}
