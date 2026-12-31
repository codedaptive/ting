// codechi:test zut
use crate::done::exit_code;

#[test]
fn zut_exit_code() {
    for (raw, expected) in [
        ("answer\n--- exit 0 ---", Some("0")),
        ("answer\n--- exit 75 ---", Some("75")),
        ("answer\n--- exit 0 ---\nmore", None),
        ("answer", None),
        ("", None),
    ] {
        assert_eq!(exit_code(raw), expected, "{raw:?}");
    }
}
