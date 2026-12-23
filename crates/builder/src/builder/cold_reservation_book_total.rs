use super::cold_reservation_book::ColdReservationBook;

impl ColdReservationBook {
    pub(super) fn total(&self) -> u64 {
        self.lock().values().sum()
    }
}
