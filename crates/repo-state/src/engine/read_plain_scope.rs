use std::path::Path;

use super::{indexed_dirty_paths, scope_digest, PlainScope, SCOPE_DIGEST_KEY};
use crate::{Revision, Vcs};
use ::source_files::ScanConfig;
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::store::{IndexCompletion, StateRead, Store, StoreError};

pub fn read_plain_scope(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    scan: &ScanConfig,
) -> Result<Option<PlainScope>, StoreError> {
    if !scan.include.is_empty() || !scan.include_ignored.is_empty() {
        return Ok(None);
    }
    let StateRead::Read { states, .. } = store.read_one_state(|_| Ok(()))? else {
        return Ok(None);
    };
    if states.len() != 1 || store.own_completion()? != IndexCompletion::Complete {
        return Ok(None);
    }
    let Some(recorded) = store
        .own_metadata(INDEXED_AT_COMMIT_KEY)?
        .filter(|s| !s.is_empty())
    else {
        return Ok(None);
    };
    let Some(previous) = indexed_dirty_paths(store, &recorded)? else {
        return Ok(None);
    };
    let Some(digest) = store
        .own_metadata(SCOPE_DIGEST_KEY)?
        .filter(|s| !s.is_empty())
    else {
        return Ok(None);
    };
    if digest != scope_digest(vcs, root) {
        return Ok(None);
    }
    Ok(Some(PlainScope {
        recorded: Revision(recorded),
        previous,
    }))
}
