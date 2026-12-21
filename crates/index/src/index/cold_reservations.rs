pub trait ColdReservations: Send + Sync {
    fn fit(&self, estimate: u64, available: u64) -> bool;
    fn release(&self);
}
