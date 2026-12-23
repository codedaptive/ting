use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use super::context_memo::ContextMemo;
use super::{ContextReads, MemoBounds, StoreContext};
use ::shared::FileSource;

impl<'a, S: ContextReads> StoreContext<'a, S> {
    pub fn with_source(
        store: &'a S,
        root: impl Into<PathBuf>,
        bounds: MemoBounds,
        source: Arc<dyn FileSource>,
    ) -> Self {
        StoreContext {
            store,
            root: root.into(),
            source,
            error: Default::default(),
            profile: Default::default(),
            memo: Mutex::new(ContextMemo::new(&bounds)),
            supertype_generation: Default::default(),
        }
    }
}
