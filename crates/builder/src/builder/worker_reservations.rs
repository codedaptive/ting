pub trait WorkerReservations: Send + Sync {
    fn fit(&self, job: &str, estimate: u64, available: u64) -> bool;
    fn release(&self, job: &str);
}
