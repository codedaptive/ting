use crate::database::base::store_error::StoreError;

pub trait LatestIndexedOutside {
    fn latest_indexed_at_outside(&self, hidden: &dyn Fn(&str) -> bool) -> Result<Option<i64>, StoreError>;
}
