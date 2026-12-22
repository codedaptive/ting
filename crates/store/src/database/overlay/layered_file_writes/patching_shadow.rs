use std::cell::Cell;
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use persistence_kit::RowStore;

use super::super::layered_store::LayeredStore;
use super::super::reference_copies::ReferenceCopies;
use super::super::shadowed_reads::ShadowedReads;
use super::patched_shadow::patched_shadow;
use super::shadow_delta::ShadowDelta;
use crate::StoreError;

impl LayeredStore {
    pub(super) fn patching_shadow<T>(
        &self,
        mut touched: BTreeSet<String>,
        mut ids: HashSet<String>,
        work: impl FnOnce(
            &dyn RowStore,
            &mut Arc<ShadowedReads>,
        ) -> Result<(T, Option<(Vec<i64>, Option<ReferenceCopies>)>), StoreError>,
    ) -> Result<T, StoreError> {
        let nodes_changed = !touched.is_empty() || !ids.is_empty();
        let delta = &Cell::default();
        self.patch_shadow_through(
            |shadow| {
                let ((value, in_place), tables) = self.layer_transaction_touching(|rows| work(rows, shadow))?;
                delta.set(ShadowDelta { tables, nodes_changed, in_place });
                Ok(value)
            },
            || {
                if !ids.is_empty() {
                    let lookup: Vec<_> = ids.iter().map(String::as_str).collect();
                    touched.extend(self.overlay.nodes_by_ids(&lookup)?.into_iter().map(|node| node.file_path));
                }
                for path in &touched {
                    ids.extend(self.overlay.nodes_by_file(path)?.into_iter().map(|node| node.id));
                }
                Ok(move |owned| patched_shadow(&self.overlay, &*self.base, owned, &touched, ids, delta.take()))
            },
        )
    }
}
