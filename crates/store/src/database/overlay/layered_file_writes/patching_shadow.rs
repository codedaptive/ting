use std::cell::Cell;
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use super::super::layered_store::LayeredStore;
use super::super::shadowed_reads::ShadowedReads;
use super::super::written_keys::WrittenKeys;
use super::patched_shadow::patched_shadow;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in super::super) fn patching_shadow<T>(
        &self,
        mut touched: BTreeSet<String>,
        mut ids: HashSet<String>,
        run: impl FnOnce(&mut Arc<ShadowedReads>) -> Result<(T, WrittenKeys), StoreError>,
    ) -> Result<T, StoreError> {
        let mut shadow = self.write_shadow()?;
        let Some(key) = self.shadow_cache.key_of(&shadow) else {
            return run(&mut shadow).map(|(value, _)| value);
        };
        let revision = self.overlay.revision()?;
        if revision == 0 || self.overlay.content_revision()? != key.1 {
            return run(&mut shadow).map(|(value, _)| value);
        }
        let written = Cell::new(None);
        let written = &written;
        self.shadow_cache.patch_through(
            shadow,
            |shadow| {
                let (value, keys) = run(shadow)?;
                written.set(Some(keys));
                Ok(value)
            },
            || {
                let content = self.overlay.content_revision().ok()?;
                let now = self.overlay.revision().ok()?;
                (now == revision.checked_add(1)?).then_some((key.0, content))
            },
            || {
                let lookup: Vec<_> = ids.iter().map(String::as_str).collect();
                touched.extend(self.overlay.nodes_by_ids(&lookup)?.into_iter().map(|node| node.file_path));
                for path in &touched {
                    ids.extend(self.overlay.nodes_by_file(path)?.into_iter().map(|node| node.id));
                }
                Ok(move |owned| patched_shadow(&self.overlay, &*self.base, owned, &touched, ids, written.take()))
            },
        )
    }
}
