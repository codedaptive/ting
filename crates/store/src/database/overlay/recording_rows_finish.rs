use super::hidden_region::HiddenRegion;
use super::recording_rows::RecordingRows;

impl<'a> RecordingRows<'a> {
    pub(super) fn finish(self) -> HiddenRegion {
        self.region.map(|region| region.into_inner().unwrap_or_else(|e| e.into_inner())).unwrap_or_default()
    }
}
