use std::sync::Mutex;

use persistence_kit::RowStore;

use super::recording_rows::RecordingRows;

impl<'a> RecordingRows<'a> {
    pub(super) fn new(inner: &'a dyn RowStore, track: bool) -> Self {
        Self { inner, written: Mutex::default(), region: track.then(Mutex::default) }
    }
}
