use persistence_kit::TypedValue::{Int, Null};

use super::record_time::record_time;
use super::{Registry, StoreRef};
use crate::StoreError;

impl Registry {
    pub fn record_unreferenced(&self, store: &StoreRef, since: Option<i64>) -> Result<(), StoreError> {
        self.transaction(|rows| record_time(rows, store, "unreferenced_since", since.map_or(Null, Int)))
    }
}
