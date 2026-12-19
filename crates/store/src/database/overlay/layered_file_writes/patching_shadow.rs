use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use super::super::layered_store::LayeredStore;
use super::super::shadowed_reads::ShadowedReads;
use super::patched_shadow::patched_shadow;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in super::super) fn patching_shadow<T>(
        &self,
        mut touched: BTreeSet<String>,
        mut ids: HashSet<String>,
        run: impl FnOnce(&mut Arc<ShadowedReads>) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.patch_shadow_through(run, || {
            let lookup: Vec<_> = ids.iter().map(String::as_str).collect();
            touched.extend(self.overlay.nodes_by_ids(&lookup)?.into_iter().map(|node| node.file_path));
            for path in &touched {
                ids.extend(self.overlay.nodes_by_file(path)?.into_iter().map(|node| node.id));
            }
            Ok(move |owned| patched_shadow(&self.overlay, &*self.base, owned, &touched, ids))
        })
    }
}
