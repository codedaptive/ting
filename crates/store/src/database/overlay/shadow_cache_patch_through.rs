use std::sync::Arc;

use super::shadow_cache::{ShadowCache, ShadowKey};
use super::shadow_with_paths::copy_shadow;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl ShadowCache {
    pub(super) fn patch_through<T, P>(
        &self,
        mut shadow: Arc<ShadowedReads>,
        run: impl FnOnce(&mut Arc<ShadowedReads>) -> Result<T, StoreError>,
        settled: impl FnOnce() -> Option<ShadowKey>,
        prepare: impl FnOnce() -> Result<P, StoreError>,
    ) -> Result<T, StoreError>
    where
        P: FnOnce(ShadowedReads) -> Result<ShadowedReads, StoreError>,
    {
        if !self.take_if(&shadow) {
            return run(&mut shadow);
        }
        let patch = prepare()?;
        let result = run(&mut shadow)?;
        let Some(key) = settled() else {
            return Ok(result);
        };
        if self.hit(&key).is_none() {
            let owned = Arc::try_unwrap(shadow).unwrap_or_else(|shared| copy_shadow(&shared));
            if let Ok(patched) = patch(owned) {
                self.keep(key, Arc::new(patched));
            }
        }
        Ok(result)
    }
}
