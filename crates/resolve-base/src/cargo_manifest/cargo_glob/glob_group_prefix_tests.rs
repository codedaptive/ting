// codechi:test zit
use super::GlobGroupPrefix;

#[test]
fn cargo_glob_group_prefixes_distinguish_lookbehind_from_named_captures() {
    let input: Vec<_> = "?<=a".encode_utf16().collect();
    let prefix = GlobGroupPrefix::new(&input, 0, input.len(), None);
    assert_eq!(prefix.look, Some((true, true)));
    assert!(!prefix.capturing);
    assert_eq!(prefix.begin, 3);
}
