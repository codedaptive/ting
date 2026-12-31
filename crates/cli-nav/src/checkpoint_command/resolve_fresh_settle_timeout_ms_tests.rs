// codechi:test zut
use super::resolve_fresh_settle_timeout_ms::resolve_fresh_settle_timeout_ms;

#[test]
fn zut_resolve_fresh_settle_timeout_ms_defaults_to_ten_minutes_and_stops_at_an_hour() {
    let rows: [(Option<&str>, u64); 9] = [
        (None, 600_000),
        (Some(""), 600_000),
        (Some("-1"), 600_000),
        (Some("abc"), 600_000),
        (Some(" 500 "), 500),
        (Some("0"), 0),
        (Some("3600000"), 3_600_000),
        (Some("3600001"), 3_600_000),
        (Some("999999999999999999999999999999"), 3_600_000),
    ];
    for (raw, expected) in rows {
        assert_eq!(resolve_fresh_settle_timeout_ms(raw), expected, "{raw:?}");
    }
}
