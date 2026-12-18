use std::collections::BTreeSet;

use super::layered_store::LayeredStore;
use super::shadowed_paths::shadowed_paths;
use super::stat_paths::stat_paths;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in crate::database) fn held_paths(&self) -> Result<BTreeSet<String>, StoreError> {
        let mut paths = shadowed_paths(&self.overlay)?;
        for path in stat_paths(&self.overlay, &*self.base)? {
            paths.remove(&path);
        }
        Ok(paths)
    }
}
