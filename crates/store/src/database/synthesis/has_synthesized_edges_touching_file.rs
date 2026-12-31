use persistence_kit::TypedValue;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::StateRead;
use crate::database::layered::SyncReads;
use crate::database::query::text_eq::text_eq;

impl Store {
    pub fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return SyncReads::has_synthesized_edges_touching_file(layer, path);
        }
        match self.read_one_state(|store| {
            let cache = store.synth_touch_cache()?;
            if cache.registered_in(path) {
                return Ok(true);
            }
            if cache.endpoints.is_empty() {
                return Ok(false);
            }
            let nodes = store.rows()
                .query_projected("nodes", &["id"], Some(&text_eq("nodes", "file_path", path)), &[], None, None)
                .map_err(StoreError::Kit)?;
            Ok(nodes.iter().any(|row| matches!(row.get("id"), Some(TypedValue::Text(id)) if cache.endpoints.contains(id))))
        })? {
            StateRead::Read { value, .. } => Ok(value),
            StateRead::Unsettled { .. } => Ok(true),
        }
    }
}
