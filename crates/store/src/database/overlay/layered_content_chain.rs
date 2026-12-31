use super::content_chain::ContentChain;
use crate::{IndexLayer, LayeredStore, StoreError};

impl ContentChain for LayeredStore {
    fn content_chain(&self) -> Result<Vec<u64>, StoreError> {
        let mut chain = vec![IndexLayer::content_revision(self)?];
        chain.extend(self.base.content_chain()?);
        Ok(chain)
    }
}
