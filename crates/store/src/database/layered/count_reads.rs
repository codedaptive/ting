use ::shared::{EdgeKind, Language, NodeKind};

use crate::database::base::store_error::StoreError;
use crate::database::counts::GraphCounts;

pub trait CountReads {
    fn counts(&self) -> Result<GraphCounts, StoreError>;
    fn pending_references_count(&self) -> Result<usize, StoreError> {
        Ok(self.counts()?.pending_references)
    }
    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError>;
    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError>;
    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError>;
    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError>;
}
