use persistence_kit::TypedValue::Int;

use super::record_time::record_time;
use super::{Registry, StoreRef};
use crate::StoreError;

impl Registry {
    pub fn record_use(&self, store: &StoreRef, at: i64) -> Result<(), StoreError> {
        self.transaction(|rows| record_time(rows, store, "last_used_at", Int(at)))
    }
}
