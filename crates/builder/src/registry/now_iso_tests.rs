// codechi:test zut
use super::now_iso::now_iso;

#[test]
fn now_iso_has_utc_millisecond_shape() {
    let timestamp = now_iso();
    let bytes = timestamp.as_bytes();
    assert_eq!(bytes.len(), 24, "{timestamp}");
    for (index, byte) in bytes.iter().enumerate() {
        match index {
            4 | 7 => assert_eq!(*byte, b'-', "{timestamp}"),
            10 => assert_eq!(*byte, b'T', "{timestamp}"),
            13 | 16 => assert_eq!(*byte, b':', "{timestamp}"),
            19 => assert_eq!(*byte, b'.', "{timestamp}"),
            23 => assert_eq!(*byte, b'Z', "{timestamp}"),
            _ => assert!(byte.is_ascii_digit(), "{timestamp}"),
        }
    }
}
