use super::cold_reservation_book::ColdReservationBook;

impl ColdReservationBook {
    pub(super) fn release(&self, id: &str) {
        self.lock().remove(id);
    }
}
