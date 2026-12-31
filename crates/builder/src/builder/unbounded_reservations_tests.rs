// codechi:test zut
use super::worker_reservations_tests::check_fit;
use super::UnboundedReservations;

#[test]
fn unbounded_fits_up_to_available_memory() {
    let reservations = UnboundedReservations::default();
    check_fit(&reservations);
    super::check_reservations_contract(&reservations, &|| reservations.0.lock().unwrap().values().sum());
}
