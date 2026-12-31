use super::SearchLease;
use std::ops::DerefMut;

impl DerefMut for SearchLease<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.reader
    }
}
