use std::path::PathBuf;

use super::{MemoBounds, StoreContext};
use ::store::Store;

impl<'a> StoreContext<'a> {
    pub fn with_memo_bounds(store: &'a Store, root: impl Into<PathBuf>, bounds: MemoBounds) -> Self {
        StoreContext::over_reads(store, root, bounds)
    }
}
