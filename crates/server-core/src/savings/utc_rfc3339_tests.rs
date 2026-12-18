// codechi:test zut
use super::utc_rfc3339;

#[test]
fn renders_second_precision_utc() {
    for (secs, text) in [
        (0, "1970-01-01T00:00:00Z"),
        (951782400, "2000-02-29T00:00:00Z"),
        (2147483647, "2038-01-19T03:14:07Z"),
    ] {
        assert_eq!(utc_rfc3339(secs), text);
    }
}
