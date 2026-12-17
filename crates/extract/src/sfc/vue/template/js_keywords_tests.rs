// codechi:test zut
use super::JS_KEYWORDS;

#[test]
fn holds_each_keyword_once() {
    let mut names = JS_KEYWORDS.to_vec();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), JS_KEYWORDS.len());
    assert!(["new", "function", "class", "typeof", "this"].iter().all(|k| JS_KEYWORDS.contains(k)));
}
