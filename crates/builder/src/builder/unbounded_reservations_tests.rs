// codechi:test zut
use super::worker_reservations_tests::check_fit;
use super::UnboundedReservations;

#[test]
fn unbounded_fits_up_to_available_memory() {
    check_fit(&UnboundedReservations);
}
