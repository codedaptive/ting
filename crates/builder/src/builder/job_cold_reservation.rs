use super::cold_reservation_book::ColdReservationBook;
use ::index::ColdReservations;

pub(super) struct JobColdReservation<'a> {
    pub(super) book: &'a ColdReservationBook,
    pub(super) id: &'a str,
}

impl ColdReservations for JobColdReservation<'_> {
    fn fit(&self, estimate: u64, available: u64) -> bool {
        self.book.fit(self.id, estimate, available)
    }

    fn release(&self) {
        self.book.release(self.id);
    }
}
