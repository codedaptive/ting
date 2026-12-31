// codechi:test zut
use super::*;
#[test]
fn thresholds_match_fork_units() {
    assert_eq!(format_bytes(1023), "1023 bytes");
    assert_eq!(format_bytes(1024), "1.0 KB");
    assert_eq!(format_bytes(1048576), "1.0 MB");
    assert_eq!(format_bytes(1280), "1.3 KB");
    assert_eq!(format_bytes(1310720), "1.3 MB");
}
