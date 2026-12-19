use std::sync::Mutex;

use persistence_kit::RowStore;

use super::hidden_region::HiddenRegion;

pub(super) struct RecordingRows<'a> {
    pub(super) inner: &'a dyn RowStore,
    pub(super) region: Option<Mutex<HiddenRegion>>,
}
