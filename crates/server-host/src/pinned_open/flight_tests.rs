// codechi:test zut
use super::flight::Flight;

#[test]
fn zut_default_flight_has_no_pass_running_none_finished_and_no_waiter() {
    let flight = Flight::default();
    assert!(!flight.running);
    assert_eq!(flight.generation, 0);
    assert_eq!(flight.waiting, 0);
}
