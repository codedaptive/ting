// codechi:test zut
use super::extension_language::extension_language;
use ::shared::Language;

#[test]
fn finds_a_mapped_extension_and_nothing_else() {
    assert_eq!(extension_language(".cuh"), Some(Language::Cpp));
    assert_eq!(extension_language(".h"), Some(Language::C));
    assert_eq!(extension_language(".css"), None);
    assert_eq!(extension_language(".TS"), None);
}
