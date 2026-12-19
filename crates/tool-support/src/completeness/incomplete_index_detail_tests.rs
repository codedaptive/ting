// codechi:test zut
use super::incomplete_index_detail;

#[test]
fn incomplete_index_detail_adds_the_waiting_clause_only_for_a_nonzero_count() {
    let rows = [
        (0, "the index's last build or sync did not finish, and a sync is finishing it"),
        (1, "the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution"),
        (2, "the index's last build or sync did not finish, and a sync is finishing it: 2 references wait for resolution"),
        (166980, "the index's last build or sync did not finish, and a sync is finishing it: 166,980 references wait for resolution"),
    ];
    for (waiting, expected) in rows {
        assert_eq!(incomplete_index_detail(waiting), expected, "{waiting}");
    }
}
