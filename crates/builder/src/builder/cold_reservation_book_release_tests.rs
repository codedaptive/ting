// codechi:test zut
use super::cold_reservation_book::ColdReservationBook;

#[test]
fn release_removes_only_the_named_reservation() {
    let book = ColdReservationBook::default();
    assert!(book.fit("a", 40, 100));
    assert!(book.fit("b", 60, 100));
    for (id, total) in [("a", 60), ("a", 60), ("missing", 60), ("b", 0)] {
        book.release(id);
        assert_eq!(book.total(), total, "id={id}");
    }
}
