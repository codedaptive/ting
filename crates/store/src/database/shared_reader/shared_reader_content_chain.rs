use crate::StoreError;
use crate::database::overlay::content_chain::ContentChain;
use super::shared_reader::SharedReader;

impl ContentChain for SharedReader {
    fn content_chain(&self) -> Result<Vec<u64>, StoreError> {
        self.pick().content_chain()
    }
}
