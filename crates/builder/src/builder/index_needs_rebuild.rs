use std::path::Path;

use crate::folder::LiveHandle;
use ::store::Store;

pub(super) fn index_needs_rebuild(db: &Path) -> bool {
    let _live = LiveHandle::open(db, "an index format check");
    Store::needs_rebuild(db)
}
