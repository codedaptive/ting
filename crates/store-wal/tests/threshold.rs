use store_wal::resolve_wal_heal_bytes;
#[test]
fn threshold_floors_fractional_mib_and_falls_back_on_invalid_input() {
    for invalid in [None, Some("NaN"), Some("1e999"), Some("-1"), Some("0"), Some("1MB")] {
        assert_eq!(resolve_wal_heal_bytes(invalid), 64 * 1024 * 1024);
    }
    assert_eq!(resolve_wal_heal_bytes(Some(" 0.1 ")), 104857);
    assert_eq!(resolve_wal_heal_bytes(Some("1e307")), u64::MAX);
}
