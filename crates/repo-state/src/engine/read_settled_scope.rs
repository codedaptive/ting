use std::path::Path;

use super::{read_layer_scope, read_plain_scope, settled_scope_of, SettledScope};
use crate::Vcs;
use ::source_files::ScanConfig;
use ::store::StoreError;

pub(crate) fn read_settled_scope(
    store: &::store::Store,
    vcs: &dyn Vcs,
    root: &Path,
    scan: &ScanConfig,
) -> Result<Option<SettledScope>, StoreError> {
    settled_scope_of(
        scan,
        || read_layer_scope(store, vcs, root),
        || read_plain_scope(store, vcs, root),
    )
}
