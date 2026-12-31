use crate::SegmentVocabReads;
use crate::database::base::store_error::StoreError;
use super::shared_reader::SharedReader;

impl SegmentVocabReads for SharedReader {
    fn name_segment_vocab_after(
        &self,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String)>, StoreError> {
        self.pick().name_segment_vocab_after(after, limit)
    }
}
