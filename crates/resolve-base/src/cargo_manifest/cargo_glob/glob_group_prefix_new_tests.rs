// codechi:test zit
use super::GlobGroupPrefix;

#[test]
fn cargo_glob_named_prefixes_follow_picomatchs_ascii_word_guard() {
    let input: Vec<_> = "?<name>a".encode_utf16().collect();
    let prefix = GlobGroupPrefix::new(&input, 0, input.len(), None);
    assert_eq!(prefix.name, Some("name".encode_utf16().collect()));
    assert_eq!(prefix.begin, 7);
    let input: Vec<_> = "?<n-a>a".encode_utf16().collect();
    assert_eq!(GlobGroupPrefix::new(&input, 0, input.len(), None).begin, 0);
}
