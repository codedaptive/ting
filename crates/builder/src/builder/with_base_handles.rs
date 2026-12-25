use std::sync::Arc;

use crate::folder::LiveHandle;

pub(super) struct WithBaseHandles<T> {
    pub(super) store: T,
    pub(super) handles: Arc<[LiveHandle]>,
}
