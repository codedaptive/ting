use ::shared::{EdgeKind, Language, NodeKind};
use crate::CountReads;
use crate::database::base::store_error::StoreError;
use crate::database::counts::GraphCounts;
use super::shared_reader::SharedReader;

impl CountReads for SharedReader {
    fn counts(&self) -> Result<GraphCounts, StoreError> {
        self.pick().counts()
    }

    fn pending_references_count(&self) -> Result<usize, StoreError> {
        self.pick().pending_references_count()
    }

    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> {
        self.pick().node_kind_counts()
    }

    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        self.pick().edge_kind_counts()
    }

    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        self.pick().file_language_counts()
    }

    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        self.pick().parsed_file_counts()
    }
}
