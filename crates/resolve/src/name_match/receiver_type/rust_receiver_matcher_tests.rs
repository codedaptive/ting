// codechi:test zut
//! The two shared Rust patterns keep the fork's pattern order and capitalized-head policy.

use super::rust_receiver_matcher::rust_receiver_matcher;

#[test]
fn u3_constructed_let_patterns_precede_annotation_patterns() {
    let read = rust_receiver_matcher("pool").unwrap();
    assert_eq!(
        read("let mut pool: Other = &mut Pool::new();"),
        ["Pool", "Other"]
    );
    assert_eq!(read("let pool= Pool { value: 0 };"), ["Pool"]);
    assert_eq!(read("let pool= Pool;"), ["Pool"]);
}

#[test]
fn regex_once_rust_receiver_boundaries_literal_unicode_and_lines() {
    for (receiver, line, expected) in [
        ("foo", "let myfoo= Bar", None),
        ("foo", "foo2: Bar", None),
        ("foo", "foo.x = Bar()", None),
        ("a.b", "aXb: Bar", None),
        ("a.b", "a.b: Bar", Some("Bar")),
        ("café", "café: Bar", Some("Bar")),
        ("café", "xcafé: Bar", None),
        ("café", "cafée: Bar", None),
        ("café", "let café= Bar", None),
        ("foo", "other\nlet foo= Bar", Some("Bar")),
        ("", " = Bar()", None),
    ] {
        let result = rust_receiver_matcher(receiver).unwrap()(line);
        assert_eq!(result.first().map(String::as_str), expected, "{receiver:?} {line:?}");
        assert!(result.len() <= 1);
    }
}

#[test]
fn u3_parameters_and_closures_need_no_let() {
    let read = rust_receiver_matcher("pool").unwrap();
    assert_eq!(read("fn use_pool(pool: &mut Pool) {}"), ["Pool"]);
    assert_eq!(read("|pool: Pool| pool.len()"), ["Pool"]);
    assert!(read("let other_pool = Pool::new();").is_empty());
    assert!(read("pool = Pool::new();").is_empty());
    assert!(read("let pool = factory();").is_empty());
}
