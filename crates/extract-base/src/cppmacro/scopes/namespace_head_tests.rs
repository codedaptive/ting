// codechi:test rit
use super::namespace_head;
use ::source_files::js::js_view;

/// The head after `namespace` at the start of `text`.
fn head(text: &str) -> Option<(String, usize)> {
    let units: Vec<u16> = text.encode_utf16().collect();
    namespace_head(&units, &js_view(&units), 9)
}

#[test]
fn reads_names_attributes_and_attribute_macros() {
    assert_eq!(head("namespace a::b {"), Some(("a::b".into(), 15)));
    assert_eq!(head("namespace [[deprecated]] c {"), Some(("c".into(), 27)));
    assert_eq!(head("namespace a::inline b {"), Some(("a::inline b".into(), 22)));
    assert_eq!(head("namespace std _GLIBCXX_VISIBILITY(default) {"), Some(("std".into(), 43)));
    assert_eq!(head("namespace /* x */ {"), Some((String::new(), 18)));
    assert_eq!(head("namespace é {"), Some(("é".into(), 12)));
}

#[test]
fn is_none_for_what_opens_no_namespace() {
    assert_eq!(head("namespace std;"), None);
    assert_eq!(head("namespace fs = std::filesystem;"), None);
    assert_eq!(head("namespace a MACRO {"), None);
    assert_eq!(head("namespace [[x"), None);
}
