use std::path::PathBuf;
use std::sync::Arc;

use super::{ContextReads, MemoBounds, StoreContext};
use ::source_files::DiskFileSource;

impl<'a, S: ContextReads> StoreContext<'a, S> {
    pub fn over_reads(store: &'a S, root: impl Into<PathBuf>, bounds: MemoBounds) -> Self {
        Self::with_source(store, root, bounds, Arc::new(DiskFileSource))
    }
}
