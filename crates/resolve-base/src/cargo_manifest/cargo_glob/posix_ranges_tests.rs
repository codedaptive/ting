// codechi:test zut
use super::posix_ranges;

#[test]
fn cargo_glob_posix_ranges_are_ascii_like_the_oracle() {
    assert_eq!(
        posix_ranges(&"lower".encode_utf16().collect::<Vec<_>>()),
        Some(vec![(97, 122)])
    );
    assert!(posix_ranges(&"unknown".encode_utf16().collect::<Vec<_>>()).is_none());
}
