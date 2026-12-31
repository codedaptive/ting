use super::reservation::Reservation;

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.book.release(self.id);
    }
}
