// codechi:test zut
use super::parse_glob_class_unit;

#[test]
fn cargo_glob_class_word_complements_cover_utf16_non_ascii_units() {
    let ranges = parse_glob_class_unit(&[92, 87], &mut 0).unwrap();
    assert!(ranges.iter().any(|(a, b)| *a <= 0xd83d && 0xd83d <= *b));
    assert!(!ranges.iter().any(|(a, b)| *a <= 97 && 97 <= *b));
}
