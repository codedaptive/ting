// codechi:test zut
use super::Language;

#[test]
fn the_default_language_is_unknown() {
    assert_eq!(Language::default(), Language::Unknown);
}
