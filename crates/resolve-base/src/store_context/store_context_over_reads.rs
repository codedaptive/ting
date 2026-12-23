use std::path::PathBuf;
use std::sync::Mutex;

use super::context_memo::ContextMemo;
use super::{ContextReads, MemoBounds, StoreContext};

impl<'a, S: ContextReads> StoreContext<'a, S> {
    pub fn over_reads(store: &'a S, root: impl Into<PathBuf>, bounds: MemoBounds) -> Self {
        StoreContext {
            store,
            root: root.into(),
            source: None,
            error: Default::default(),
            profile: Default::default(),
            memo: Mutex::new(ContextMemo::new(&bounds)),
            supertype_generation: Default::default(),
        }
    }
}
