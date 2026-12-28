use persistence_kit::RowStore;

use super::layer_matches::layer_matches;
use super::OwnLayerKey;
use crate::StoreError;

pub(super) fn layer_has_job(rows: &dyn RowStore, key: &OwnLayerKey) -> Result<bool, StoreError> {
    let jobs = "registry_jobs";
    Ok(rows.count(jobs, Some(&layer_matches(rows, jobs, key)?)).map_err(StoreError::Kit)? > 0)
}
