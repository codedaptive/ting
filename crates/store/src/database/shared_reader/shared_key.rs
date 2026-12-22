use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::{OverlayBase, StoreError};

#[derive(Debug, Eq, Hash, PartialEq)]
pub(in crate::database) struct SharedKey {
    pub(super) identity: (u64, u64),
    pub(super) path: PathBuf,
    pub(super) below: Option<usize>,
}

pub(super) fn shared_key(
    path: &Path,
    below: Option<&Arc<dyn OverlayBase>>,
) -> Result<SharedKey, StoreError> {
    Ok(SharedKey {
        identity: shared::file_identity(path).ok_or_else(|| StoreError::NoIndex {
            path: path.to_path_buf(),
        })?,
        path: shared::git::canonical_path(path),
        below: below.map(|base| Arc::as_ptr(base) as *const () as usize),
    })
}
