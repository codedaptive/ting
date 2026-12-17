// codechi:test zut
use super::iso_utc;

#[test]
fn writes_what_to_iso_string_writes() {
    // Each value read from Node: new Date(ms).toISOString().
    assert_eq!(iso_utc(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(iso_utc(1_761_912_896_789), "2025-10-31T12:14:56.789Z");
    assert_eq!(iso_utc(951_782_400_000), "2000-02-29T00:00:00.000Z");
    assert_eq!(iso_utc(4_102_444_799_999), "2099-12-31T23:59:59.999Z");
    assert_eq!(iso_utc(-1), "1969-12-31T23:59:59.999Z");
}
