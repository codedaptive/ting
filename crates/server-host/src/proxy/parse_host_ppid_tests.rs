// codechi:test zut
use super::parse_host_ppid;

#[test]
fn only_a_real_pid_counts() {
    assert_eq!(parse_host_ppid(Some("4242")), Some(4242));
    for raw in [
        None,
        Some(""),
        Some("1"),
        Some("0"),
        Some("-5"),
        Some("1.5"),
        Some("x"),
    ] {
        assert_eq!(parse_host_ppid(raw), None, "{raw:?}");
    }
}
