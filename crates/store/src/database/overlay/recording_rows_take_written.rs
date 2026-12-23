use super::recording_rows::RecordingRows;
use super::written_keys::WrittenKeys;

impl RecordingRows<'_> {
    pub(super) fn take_written(&self) -> WrittenKeys {
        std::mem::take(&mut *self.written.lock().unwrap_or_else(|e| e.into_inner()))
    }
}
