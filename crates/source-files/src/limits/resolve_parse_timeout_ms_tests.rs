// codechi:test zut
use super::resolve_parse_timeout_ms;

#[test]
fn reads_the_override_as_the_fork_does() {
    let rows: [(Option<&str>, u32); 15] = [
        (None, 10000),
        (Some(""), 10000),
        (Some("5000"), 5000),
        (Some(" 2500 "), 2500),
        (Some("1500.9"), 1500),
        (Some("1e4"), 10000),
        (Some("0x10"), 16),
        (Some("0"), 10000),
        (Some("-5"), 10000),
        (Some("abc"), 10000),
        (Some("Infinity"), 10000),
        (Some("0.5"), 0),
        (Some("12ms"), 10000),
        (Some("1_000"), 10000),
        (Some("99999999999"), 4294967295),
    ];
    for (env_val, expected) in rows {
        assert_eq!(resolve_parse_timeout_ms(env_val), expected, "env value {env_val:?}");
    }
}
