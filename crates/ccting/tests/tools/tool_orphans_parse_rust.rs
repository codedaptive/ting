// codechi:test rit
use ::tool_orphans::parse::{parse_rust, LineSpan};

#[test]
fn rit_plain_test_attribute_marks_the_next_item() {
    let parsed = parse_rust("#[test]\nfn plain() {}\n").unwrap();
    assert!(parsed.decls_at(1, Some(0), "plain")[0].test);
}

#[test]
fn rit_tokio_test_attribute_marks_the_next_item() {
    let parsed = parse_rust("#[tokio::test]\nfn async_case() {}\n").unwrap();
    assert!(parsed.decls_at(1, Some(0), "async_case")[0].test);
}

#[test]
fn rit_deeply_qualified_test_attribute_marks_the_next_item() {
    let parsed = parse_rust("#[a::b::test]\nfn qualified() {}\n").unwrap();
    assert!(parsed.decls_at(1, Some(0), "qualified")[0].test);
}

#[test]
fn rit_rstest_attribute_marks_the_next_item() {
    let parsed = parse_rust("#[rstest]\nfn parameterized() {}\n").unwrap();
    assert!(parsed.decls_at(1, Some(0), "parameterized")[0].test);
}

#[test]
fn rit_multiline_test_attribute_marks_the_next_item() {
    let parsed = parse_rust("#[tokio::test(\n    flavor = \"current_thread\"\n)]\nfn multiline() {}\n").unwrap();
    assert!(parsed.decls_at(3, Some(0), "multiline")[0].test);
}

#[test]
fn rit_doc_comment_and_other_attribute_do_not_break_test_attribute_run() {
    let parsed = parse_rust("#[test]\n/// explanation\n#[allow(dead_code)]\nfn documented() {}\n").unwrap();
    assert!(parsed.decls_at(3, Some(0), "documented")[0].test);
}

#[test]
fn rit_attribute_on_previous_item_does_not_mark_next_item() {
    let parsed = parse_rust("#[test] fn smoke() {}\nfn production() {}\n").unwrap();
    assert!(parsed.decls_at(0, Some(8), "smoke")[0].test);
    assert!(parsed.decls_at(1, None, "production").is_empty());
}

#[test]
fn rit_test_attribute_text_in_string_marks_nothing() {
    let parsed = parse_rust("const TEXT: &str = \"#[test]\";\nfn production() {}\n").unwrap();
    assert!(parsed.decls.is_empty());
}

#[test]
fn rit_cfg_test_with_comment_is_a_module_range() {
    let parsed = parse_rust("#[cfg(test /* c */)]\nmod checks {\n}\n").unwrap();
    assert_eq!(parsed.cfg_test, vec![LineSpan { start: 1, end: 3 }]);
}

#[test]
fn rit_cfg_test_on_out_of_line_module_has_no_range() {
    let parsed = parse_rust("#[cfg(test)]\nmod t;\n").unwrap();
    assert!(parsed.cfg_test.is_empty());
}

#[test]
fn rit_inner_cfg_test_attribute_has_no_module_range() {
    let parsed = parse_rust("#![cfg(test)]\nmod t {}\n").unwrap();
    assert!(parsed.cfg_test.is_empty());
}

#[test]
fn rit_compound_cfg_test_has_no_module_range() {
    let parsed = parse_rust("#[cfg(all(test, x))]\nmod t {}\n").unwrap();
    assert!(parsed.cfg_test.is_empty());
}

#[test]
fn rit_cfg_test_ranges_are_sorted_by_start_line() {
    let parsed = parse_rust("#[cfg(test)]\nmod first {}\n#[cfg(test)]\nmod second {}\n").unwrap();
    assert_eq!(parsed.cfg_test, vec![LineSpan { start: 1, end: 2 }, LineSpan { start: 3, end: 4 }]);
}
