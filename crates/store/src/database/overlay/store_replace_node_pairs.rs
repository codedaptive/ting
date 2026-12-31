use super::layer_of::layer_of;
use crate::{NodePair, Store, StoreError};

impl Store {
    pub fn replace_node_pairs(&self, path: &str, pairs: &[NodePair]) -> Result<usize, StoreError> {
        layer_of(self)?.replace_node_pairs(path, pairs)
    }
}
