use super::content_chain::ContentChain;
use crate::{Store, StoreError};

impl ContentChain for Store {
    fn content_chain(&self) -> Result<Vec<u64>, StoreError> {
        match &self.layer {
            Some(layer) => layer.content_chain(),
            None => Ok(vec![self.content_revision()?]),
        }
    }
}
