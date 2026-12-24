// codechi:test zut
use super::lock_temp_suffix;

#[test]
fn lock_temp_suffix_cases() {
    for (pid, nanos, n, expected) in [
        (123, 1_735_000_000_000_000_000, 0, ".123.1735000000000000000.0.tmp"),
        (9, 5, 2, ".9.5.2.tmp"),
    ] {
        assert_eq!(lock_temp_suffix(pid, nanos, n), expected);
    }
}
