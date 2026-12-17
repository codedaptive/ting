// codechi:test zut
use super::is_raw_string_prefix;

#[test]
fn takes_the_five_prefixes_only() {
    for word in [&b"R"[..], b"u8R", b"uR", b"UR", b"LR"] {
        assert!(is_raw_string_prefix(word));
    }
    for word in [&b"r"[..], b"u8", b"xR", b"U8R", b""] {
        assert!(!is_raw_string_prefix(word));
    }
}
