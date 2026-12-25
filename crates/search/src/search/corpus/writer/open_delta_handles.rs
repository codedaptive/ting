use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::Storage;
use ::store::location::search_delta_path;

use super::delta_handles::DeltaHandles;
use super::writer_busy_timeout::WRITER_BUSY_TIMEOUT_SECS;
use crate::search::corpus::sidecar_storage::sidecar_storage;

pub(super) fn open_delta_handles(sidecar: &Path) -> Result<DeltaHandles, String> {
    let storage: Arc<dyn Storage> = Arc::new(sidecar_storage(
        &search_delta_path(sidecar),
        WRITER_BUSY_TIMEOUT_SECS,
    )?);
    let store = InvertedIndexStore::open_for_storage(&storage)
        .map_err(|err| format!("search sidecar: opening the delta tier: {err}"))?;
    Ok(DeltaHandles { storage, store })
}
