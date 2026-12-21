use super::cold_reservation_book::ColdReservationBook;

impl ColdReservationBook {
    pub(super) fn fit(&self, id: &str, estimate: u64, available: u64) -> bool {
        let mut reservations = self.lock();
        reservations.remove(id);
        let share = reservations.values().copied().fold(available, u64::saturating_sub);
        if estimate > share {
            return false;
        }
        reservations.insert(id.to_owned(), estimate);
        true
    }
}
