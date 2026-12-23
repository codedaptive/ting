use std::sync::Mutex;

use persistence_kit::RowStore;

use super::hidden_region::HiddenRegion;
use super::written_keys::WrittenKeys;

pub(super) struct RecordingRows<'a> {
    pub(super) inner: &'a dyn RowStore,
    pub(super) written: Mutex<WrittenKeys>,
    pub(super) region: Option<Mutex<HiddenRegion>>,
}
