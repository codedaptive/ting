use std::ops::Deref;

use super::store_use::StoreUse;
use ::store::Store;

impl Deref for StoreUse<'_> {
    type Target = Store;

    fn deref(&self) -> &Store {
        &self.store
    }
}
