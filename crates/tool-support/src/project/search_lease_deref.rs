use super::SearchLease;
use ::search::search::corpus::SearchReader;
use std::ops::Deref;

impl Deref for SearchLease<'_> {
    type Target = Option<SearchReader>;

    fn deref(&self) -> &Self::Target {
        &self.reader
    }
}
