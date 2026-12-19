use crate::StoreError;

pub trait ContentChain {
    fn content_chain(&self) -> Result<Vec<u64>, StoreError>;
}
