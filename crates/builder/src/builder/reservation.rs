use super::WorkerReservations;

pub(super) struct Reservation<'a> {
    pub(super) book: &'a dyn WorkerReservations,
    pub(super) id: &'a str,
}
