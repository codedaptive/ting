use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::{CountReads, SegmentVocabReads};
use crate::database::segment_vocab::any_name_has_segment::any_name_has_segment;
use crate::database::segment_vocab::insert_name_segments::insert_name_segments;

impl LayeredStore {
    pub(in crate::database) fn heal_segment_vocab_if_empty(
        &self,
        before_write: impl FnOnce() -> Result<(), StoreError>,
    ) -> Result<bool, StoreError> {
        if SegmentVocabReads::name_segment_vocab_after(self, None, 1).map_or(true, |rows| !rows.is_empty()) {
            return Ok(true);
        }
        if CountReads::counts(self)?.nodes == 0 {
            return Ok(false);
        }
        self.overlay.require_writer()?;
        let mut before_write = Some(before_write);
        self.merged_segmentable_name_pages(|names| {
            if !any_name_has_segment(names.iter().copied()) {
                return Ok(());
            }
            if let Some(f) = before_write.take() {
                f()?;
            }
            self.layer_transaction(|rows| names.iter().try_for_each(|name| insert_name_segments(rows, name)))
        })?;
        Ok(true)
    }
}
