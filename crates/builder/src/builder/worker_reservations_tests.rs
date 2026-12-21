// codechi:test zut
use super::WorkerReservations;

pub(super) fn check_fit(reservations: &dyn WorkerReservations) {
    for (estimate, available, fits) in [(3, 4, true), (4, 4, true), (5, 4, false), (0, 0, true)] {
        assert_eq!(reservations.fit("j", estimate, available), fits, "{estimate}/{available}");
    }
    reservations.release("j");
}
