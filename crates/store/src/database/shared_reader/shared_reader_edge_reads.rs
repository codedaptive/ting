use ::shared::{Edge, EdgeKind};
use crate::EdgeReads;
use crate::database::base::store_error::StoreError;
use super::shared_reader::SharedReader;

impl EdgeReads for SharedReader {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        self.pick().edges_out(id, kinds)
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        self.pick().edges_in(id, kinds)
    }

    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        self.pick().edges_out_of(ids, kinds)
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        self.pick().edges_into(ids, kinds)
    }

    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        self.pick().edges_of_kind(kinds)
    }
}
