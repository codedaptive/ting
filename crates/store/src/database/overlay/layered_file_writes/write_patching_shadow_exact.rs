use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use persistence_kit::RowStore;

use super::super::layered_store::LayeredStore;
use super::super::reference_copies::ReferenceCopies;
use super::super::shadowed_reads::ShadowedReads;
use crate::StoreError;

impl LayeredStore {
    pub(in super::super) fn write_patching_shadow_exact<T>(
        &self,
        touched: BTreeSet<String>,
        ids: HashSet<String>,
        work: impl FnOnce(
            &dyn RowStore,
            &mut Arc<ShadowedReads>,
        ) -> Result<(T, (Vec<i64>, Option<ReferenceCopies>)), StoreError>,
    ) -> Result<T, StoreError> {
        self.patching_shadow(touched, ids, |rows, shadow| {
            let (value, changes) = work(rows, shadow)?;
            Ok((value, Some(changes)))
        })
    }
}
