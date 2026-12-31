// codechi:test zut
use super::cold_reservation_book::ColdReservationBook;

#[test]
fn fit_accounts_for_other_reservations_and_replaces_its_own() {
    let book = ColdReservationBook::default();
    for (label, id, estimate, available, expected, total) in [
        ("first", "a", 40, 100, true, 40),
        ("second exact share", "b", 60, 100, true, 100),
        ("own reservation not double counted", "a", 40, 100, true, 100),
        ("replace with smaller", "a", 20, 100, true, 80),
        ("too large removes own reservation", "b", 81, 100, false, 20),
        ("fits the share freed by the refused request", "c", 80, 100, true, 100),
        ("available below other reservations", "a", 1, 79, false, 80),
    ] {
        assert_eq!(book.fit(id, estimate, available), expected, "{label}");
        assert_eq!(book.total(), total, "{label}");
    }
}
