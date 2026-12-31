// codechi:test zut
use super::cold_in_memory_fits::cold_in_memory_fits;

#[test]
fn zut_cold_in_memory_fits() {
    for (label, estimate, available, expected) in [
        ("past old third", 3_001, 9_000, true),
        ("exact available", 9_000, 9_000, true),
        ("over available", 9_001, 9_000, false),
        ("empty", 0, 0, true),
        ("no memory", 1, 0, false),
        ("all available", 10, 10, true),
        ("over available small", 11, 10, false),
    ] {
        assert_eq!(cold_in_memory_fits(estimate, available, None), expected, "{label}");
    }
}
