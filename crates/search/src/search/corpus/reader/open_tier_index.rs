use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::Storage;
use store::location::admit_existing;

use super::admit_error_text::admit_error_text;
use ::shared::file_identity;
use super::reader_busy_timeout::READER_BUSY_TIMEOUT_SECS;
use super::tier_index::TierIndex;
use crate::search::corpus::match_parameters::MATCH_PARAMETERS;
use crate::search::corpus::sidecar_opening_text::sidecar_opening_text;
use ::fts_tokens::fts_tokens;

pub(super) fn open_tier_index(path: &Path) -> Result<Option<TierIndex>, String> {
    let Some(before) = file_identity(path) else {
        return Ok(None);
    };
    let moved = || file_identity(path) != Some(before);
    let Some(storage) =
        admit_existing(path, READER_BUSY_TIMEOUT_SECS).map_err(|err| admit_error_text(path, err))?
    else {
        return Ok(None);
    };
    let storage: Arc<dyn Storage> = Arc::new(storage);
    let store = match InvertedIndexStore::open_readonly_for_storage(&storage) {
        Ok(store) => store,
        Err(_) if moved() => return Ok(None),
        Err(err) => return Err(sidecar_opening_text(path, err)),
    };
    let (index, terms) = match store.build_index(MATCH_PARAMETERS) {
        Ok(built) => built,
        Err(_) if moved() => return Ok(None),
        Err(err) => return Err(format!("search sidecar: loading {}: {err}", path.display())),
    };
    drop(store);
    if moved() {
        return Ok(None);
    }
    let mut vocabulary: Vec<String> = terms
        .keys()
        .filter(|term| !fts_tokens(term).is_empty())
        .cloned()
        .collect();
    vocabulary.sort();
    Ok(Some(TierIndex {
        index,
        terms,
        vocabulary,
    }))
}
