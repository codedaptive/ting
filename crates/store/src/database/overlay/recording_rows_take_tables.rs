use super::recording_rows::RecordingRows;

impl<'a> RecordingRows<'a> {
    pub(super) fn take_tables(&mut self) -> std::collections::BTreeSet<String> {
        std::mem::take(self.tables.get_mut().unwrap_or_else(|e| e.into_inner()))
    }
}
