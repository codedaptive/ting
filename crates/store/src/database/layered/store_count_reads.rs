use ::shared::{EdgeKind, Language, NodeKind};

use super::count_reads::CountReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::counts::GraphCounts;

impl CountReads for Store {
    fn counts(&self) -> Result<GraphCounts, StoreError> {
        Store::counts(self)
    }

    fn pending_references_count(&self) -> Result<usize, StoreError> {
        Store::pending_references_count(self)
    }

    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> {
        Store::node_kind_counts(self)
    }

    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        Store::edge_kind_counts(self)
    }

    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        Store::file_language_counts(self)
    }

    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        Store::parsed_file_counts(self)
    }
}
