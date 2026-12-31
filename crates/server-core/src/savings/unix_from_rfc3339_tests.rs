// codechi:test zut
use super::unix_from_rfc3339;

#[test]
fn reads_only_valid_utc_seconds() {
    for (text, secs) in [
        ("1970-01-01T00:00:00Z", Some(0)),
        ("2000-02-29T00:00:00Z", Some(951782400)),
        ("2038-01-19T03:14:07Z", Some(2147483647)),
        ("1969-12-31T23:59:59Z", None),
        ("2100-02-29T00:00:00Z", None),
        ("2000-01-01T24:00:00Z", None),
        ("2000-01-01", None),
    ] {
        assert_eq!(unix_from_rfc3339(text), secs, "{text}");
    }
}
