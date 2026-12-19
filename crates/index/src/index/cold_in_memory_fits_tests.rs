// codechi:test zut
use super::cold_in_memory_fits::cold_in_memory_fits;

#[test]
fn zut_cold_in_memory_fits() {
    for (label, estimate, available, expected) in [
        ("exact share", 3_000, 9_000, true),
        ("over share", 3_001, 9_000, false),
        ("empty", 0, 0, true),
        ("no memory", 1, 0, false),
        ("rounded down", 3, 10, true),
        ("no rounding up", 4, 10, false),
    ] {
        assert_eq!(cold_in_memory_fits(estimate, available), expected, "{label}");
    }
}
