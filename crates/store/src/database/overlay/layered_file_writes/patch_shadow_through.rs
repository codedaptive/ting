use std::sync::Arc;

use super::super::layered_store::LayeredStore;
use super::super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(super) fn patch_shadow_through<T, P>(
        &self,
        run: impl FnOnce(&mut Arc<ShadowedReads>) -> Result<T, StoreError>,
        prepare: impl FnOnce() -> Result<P, StoreError>,
    ) -> Result<T, StoreError>
    where
        P: FnOnce(ShadowedReads) -> Result<ShadowedReads, StoreError>,
    {
        let mut shadow = self.write_shadow()?;
        let Some(key) = self.shadow_cache.key_of(&shadow) else {
            return run(&mut shadow);
        };
        let revision = self.overlay.revision()?;
        if revision == 0 || self.overlay.content_revision()? != key.1 {
            return run(&mut shadow);
        }
        self.shadow_cache.patch_through(
            shadow,
            run,
            || {
                let content = self.overlay.content_revision().ok()?;
                let now = self.overlay.revision().ok()?;
                (now == revision.checked_add(1)?).then_some((key.0, content))
            },
            prepare,
        )
    }
}
