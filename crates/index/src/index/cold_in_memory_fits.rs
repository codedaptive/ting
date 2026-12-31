use super::ColdReservations;

pub(crate) fn cold_in_memory_fits(
    estimate: u64,
    available: u64,
    reservations: Option<&dyn ColdReservations>,
) -> bool {
    match reservations {
        Some(book) => book.fit(estimate, available),
        None => estimate <= available,
    }
}
