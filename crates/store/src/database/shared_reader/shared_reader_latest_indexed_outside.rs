use crate::database::base::store_error::StoreError;
use crate::database::overlay::latest_indexed_outside::LatestIndexedOutside;
use super::shared_reader::SharedReader;

impl LatestIndexedOutside for SharedReader {
    fn latest_indexed_at_outside(&self, hidden: &dyn Fn(&str) -> bool) -> Result<Option<i64>, StoreError> {
        self.pick().latest_indexed_at_outside(hidden)
    }
}
