// codechi:test zut
use super::is_sqlite_sized::is_sqlite_sized;

#[test]
fn is_sqlite_sized_cases() {
    for (is_file, len, expected) in [
        (true, 0, false),
        (true, 99, false),
        (true, 100, true),
        (true, 101, true),
        (true, u64::MAX, true),
        (false, 0, false),
        (false, 100, false),
        (false, 4096, false),
    ] {
        assert_eq!(is_sqlite_sized(is_file, len), expected, "is_file={is_file} len={len}");
    }
}
