use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

use ::shared::FileSource;

use super::context_memo::ContextMemo;
use super::ContextProfile;
use ::store::Store;
use ::store::StoreError;

pub struct StoreContext<'a, S = Store> {
    pub(super) store: &'a S,
    pub(super) root: PathBuf,
    pub(super) source: Option<Arc<dyn FileSource>>,
    pub(super) error: Mutex<Option<StoreError>>,
    pub(super) profile: Mutex<ContextProfile>,
    pub(super) memo: Mutex<ContextMemo>,
    pub(super) supertype_generation: AtomicU64,
}
