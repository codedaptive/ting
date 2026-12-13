//! `open_tier_index`: open a tier file for reading and load its postings.

use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::Storage;
use store::location::admit_existing;

use super::admit_error_text::admit_error_text;
use super::file_identity::file_identity;
use super::match_parameters::MATCH_PARAMETERS;
use super::reader_busy_timeout::READER_BUSY_TIMEOUT_SECS;
use super::tier_index::TierIndex;
use ::fts_tokens::fts_tokens;
use search_sidecar::sidecar_opening_text;

/// The tier at `path`, or `None` when there is no such file (a delta not created yet, or a base a rebuild has just
/// replaced) or it was deleted or replaced while this opened it. The Kit's `open_readonly_for_storage` uses a
/// read-only connection and no DDL; `build_index` loads the postings and term map into memory, then the store is
/// dropped. The tier is the state of the file now, independent of later writes or deletion. Its load cost (7 s at
/// 200k nodes, design note section 4) is paid by the call whose generation check found the new tier.
///
/// The open never creates a file (store's `admit_existing` opens only an existing one). A tier deleted or replaced
/// while it loaded (a rebuild, or a discard and a new writer's file at the path) leaves the load reading the old file
/// or one not yet complete; comparing `file_identity` before and after answers `None` for it.
pub(super) fn open_tier_index(path: &Path) -> Result<Option<TierIndex>, String> {
    let Some(before) = file_identity(path) else {
        return Ok(None);
    };
    let moved = || file_identity(path) != Some(before);
    let Some(storage) = admit_existing(path, READER_BUSY_TIMEOUT_SECS)
        .map_err(|err| admit_error_text(path, err))?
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
    // Format-1/2 tiers can hold padding postings under " "; format 3 adds none. Exclude tokenless terms from the
    // vocabulary because no FTS5 query can name them, while keeping the Kit's whole term map for query_pairs.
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
