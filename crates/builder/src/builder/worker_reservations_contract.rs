use super::WorkerReservations;

pub fn check_reservations_contract(reservations: &dyn WorkerReservations, total: &dyn Fn() -> u64) {
    for (estimate, fits, expected) in [(40, true, 40), (20, true, 20), (200, false, 0)] {
        assert_eq!(reservations.fit("a", estimate, 100), fits, "estimate {estimate}");
        assert_eq!(total(), expected, "estimate {estimate}");
    }
    reservations.release("a");
    assert_eq!(total(), 0);
}
