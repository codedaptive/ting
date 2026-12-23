use std::collections::HashMap;
use std::sync::Mutex;

use super::WorkerReservations;

#[derive(Default)]
pub struct UnboundedReservations(pub(super) Mutex<HashMap<String, u64>>);

impl WorkerReservations for UnboundedReservations {
    fn fit(&self, job: &str, estimate: u64, available: u64) -> bool {
        if estimate > available {
            self.release(job);
            return false;
        }
        self.0.lock().unwrap_or_else(|e| e.into_inner()).insert(job.into(), estimate);
        true
    }

    fn release(&self, job: &str) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).remove(job);
    }
}
