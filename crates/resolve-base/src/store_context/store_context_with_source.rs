use std::path::PathBuf;
use std::sync::Arc;

use super::{ContextReads, MemoBounds, StoreContext};
use ::shared::FileSource;

impl<'a, S: ContextReads> StoreContext<'a, S> {
    pub fn with_source(
        store: &'a S,
        root: impl Into<PathBuf>,
        bounds: MemoBounds,
        source: Arc<dyn FileSource>,
    ) -> Self {
        let mut context = Self::over_reads(store, root, bounds);
        context.source = Some(source);
        context
    }
}
