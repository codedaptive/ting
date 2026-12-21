use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

#[derive(Default)]
pub(super) struct ColdReservationBook(Mutex<HashMap<String, u64>>);

impl ColdReservationBook {
    pub(super) fn lock(&self) -> MutexGuard<'_, HashMap<String, u64>> {
        self.0.lock().unwrap_or_else(|error| error.into_inner())
    }
}
