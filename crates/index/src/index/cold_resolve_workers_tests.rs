// codechi:test zut
use super::cold_resolve_workers::cold_resolve_workers;

#[test]
fn zut_cold_resolve_workers() {
    for (label, parallel, workers, available, expected) in [
        ("serial", false, Some(8), 10, 1),
        ("explicit minimum", true, Some(0), 10, 1),
        ("explicit", true, Some(6), 2, 6),
        ("explicit cap", true, Some(17), 30, 16),
        ("auto minimum", true, None, 0, 2),
        ("auto", true, None, 8, 7),
        ("auto cap", true, None, 32, 16),
    ] {
        assert_eq!(cold_resolve_workers(parallel, workers, available), expected, "{label}");
    }
}
