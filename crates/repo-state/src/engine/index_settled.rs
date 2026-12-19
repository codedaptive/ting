use std::path::Path;

use super::read_settled_scope;
use crate::Vcs;
use ::source_files::ScanConfig;
use ::store::StoreError;

pub fn index_settled(
    store: &::store::Store,
    vcs: &dyn Vcs,
    root: &Path,
    scan: &ScanConfig,
) -> Result<bool, StoreError> {
    Ok(read_settled_scope(store, vcs, root, scan)?.is_some())
}
