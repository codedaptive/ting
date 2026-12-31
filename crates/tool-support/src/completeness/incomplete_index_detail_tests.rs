// codechi:test zut
use super::incomplete_index_detail;

#[test]
fn incomplete_index_detail_adds_the_waiting_clause_only_for_a_nonzero_count() {
    let rows: [(usize, &[&str], &str); 7] = [
        (0, &[], "the index's last build or sync did not finish, and a sync is finishing it"),
        (1, &[], "the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution"),
        (2, &[], "the index's last build or sync did not finish, and a sync is finishing it: 2 references wait for resolution"),
        (166980, &[], "the index's last build or sync did not finish, and a sync is finishing it: 166,980 references wait for resolution"),
        (0, &["x"], "the index's last build or sync did not finish in x, and a sync is finishing it"),
        (2, &["crates/a", "crates/b"], "the index's last build or sync did not finish in crates/a, crates/b, and a sync is finishing it: 2 references wait for resolution"),
        (166980, &["a", "b", "c", "d", "e", "f", "g"], "the index's last build or sync did not finish in a, b, c, d, e, +2 more, and a sync is finishing it: 166,980 references wait for resolution"),
    ];
    for (waiting, names, expected) in rows {
        assert_eq!(incomplete_index_detail(waiting, names), expected, "{waiting} {names:?}");
    }
}
