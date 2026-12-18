use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use persistence_kit::RowStore;

use super::super::layered_store::LayeredStore;
use super::super::shadowed_reads::ShadowedReads;
use super::patched_shadow::patched_shadow;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(super) fn write_patching_shadow<T>(
        &self,
        mut touched: BTreeSet<String>,
        mut ids: HashSet<String>,
        work: impl FnOnce(&dyn RowStore, &mut Arc<ShadowedReads>) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let mut shadow = self.write_shadow()?;
        let key = self
            .shadow_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            .filter(|(_, cached)| Arc::ptr_eq(cached, &shadow))
            .map(|(key, _)| *key);
        let Some(key) = key else {
            return self.overlay.write_transaction(|rows| work(rows, &mut shadow));
        };
        let revision = self.overlay.revision()?;
        if revision == 0 || self.overlay.content_revision()? != key.1 {
            return self.overlay.write_transaction(|rows| work(rows, &mut shadow));
        }
        let mut cache = self.shadow_cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if !cache.as_ref().is_some_and(|(_, cached)| Arc::ptr_eq(cached, &shadow)) {
            drop(cache);
            return self.overlay.write_transaction(|rows| work(rows, &mut shadow));
        }
        cache.take();
        drop(cache);
        let lookup: Vec<_> = ids.iter().map(String::as_str).collect();
        touched.extend(self.overlay.nodes_by_ids(&lookup)?.into_iter().map(|node| node.file_path));
        for path in &touched {
            ids.extend(self.overlay.nodes_by_file(path)?.into_iter().map(|node| node.id));
        }
        let result = self.overlay.write_transaction(|rows| work(rows, &mut shadow))?;
        let mut cache = self.shadow_cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if cache.is_some() {
            return Ok(result);
        }
        *cache = self.overlay.content_revision().ok().and_then(|content| {
            if self.overlay.revision().ok()? != revision.checked_add(1)? {
                return None;
            }
            let owned = Arc::try_unwrap(shadow).ok()?;
            let patched = patched_shadow(&self.overlay, &*self.base, owned, &touched, ids).ok()?;
            Some(((key.0, content), Arc::new(patched)))
        });
        Ok(result)
    }
}
