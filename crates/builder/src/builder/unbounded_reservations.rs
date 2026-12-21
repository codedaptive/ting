use super::WorkerReservations;

pub struct UnboundedReservations;

impl WorkerReservations for UnboundedReservations {
    fn fit(&self, _job: &str, estimate: u64, available: u64) -> bool {
        estimate <= available
    }

    fn release(&self, _job: &str) {}
}
