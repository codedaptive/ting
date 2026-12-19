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
        let Some(key) = self.shadow_cache.key_of(&shadow) else {
            return self.overlay.write_transaction(|rows| work(rows, &mut shadow));
        };
        let revision = self.overlay.revision()?;
        if revision == 0 || self.overlay.content_revision()? != key.1 || !self.shadow_cache.take_if(&shadow) {
            return self.overlay.write_transaction(|rows| work(rows, &mut shadow));
        }
        let lookup: Vec<_> = ids.iter().map(String::as_str).collect();
        touched.extend(self.overlay.nodes_by_ids(&lookup)?.into_iter().map(|node| node.file_path));
        for path in &touched {
            ids.extend(self.overlay.nodes_by_file(path)?.into_iter().map(|node| node.id));
        }
        let result = self.overlay.write_transaction(|rows| work(rows, &mut shadow))?;
        let Ok(content) = self.overlay.content_revision() else {
            return Ok(result);
        };
        let patched_key = (key.0, content);
        let now = self.overlay.revision().ok();
        if self.shadow_cache.hit(patched_key).is_some() || now.is_none() || now != revision.checked_add(1) {
            return Ok(result);
        }
        let Ok(owned) = Arc::try_unwrap(shadow) else {
            return Ok(result);
        };
        if let Ok(patched) = patched_shadow(&self.overlay, &*self.base, owned, &touched, ids) {
            self.shadow_cache.keep(patched_key, Arc::new(patched));
        }
        Ok(result)
    }
}
