use super::ColdReservations;

pub(super) struct ColdReservationGuard<'a>(pub(super) &'a dyn ColdReservations);

impl Drop for ColdReservationGuard<'_> {
    fn drop(&mut self) {
        self.0.release();
    }
}
