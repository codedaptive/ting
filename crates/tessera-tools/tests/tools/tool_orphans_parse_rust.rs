//! Rust test attributes mark a declaration. Only an inline cfg(test) module also has a range.
use ::tool_orphans::parse::{parse_rust, LineSpan};

fn marked(source: &str, line: u32, symbol: &str) {
    assert!(parse_rust(source).unwrap().decls_at(line, Some(0), symbol)[0].test);
}

fn modules(source: &str, spans: &[(u32, u32)]) {
    let expected: Vec<_> = spans.iter().map(|&(start, end)| LineSpan { start, end }).collect();
    assert_eq!(parse_rust(source).unwrap().cfg_test, expected);
}

fn rit_attribute_on_previous_item_does_not_mark_next_item() {
    let parsed = parse_rust("#[test] fn smoke() {}\nfn production() {}\n").unwrap();
    assert!(parsed.decls_at(0, Some(8), "smoke")[0].test);
    assert!(parsed.decls_at(1, None, "production").is_empty());
}

fn rit_test_attribute_text_in_string_marks_nothing() {
    let parsed = parse_rust("const TEXT: &str = \"#[test]\";\nfn production() {}\n").unwrap();
    assert!(parsed.decls.is_empty());
}

fn attributes(cases: &mut crate::Cases) {
    rows!(cases, marked;
        rit_plain_test_attribute_marks_the_next_item: ("#[test]\nfn plain() {}\n", 1, "plain"),
        rit_tokio_test_attribute_marks_the_next_item: ("#[tokio::test]\nfn async_case() {}\n", 1, "async_case"),
        rit_deeply_qualified_test_attribute_marks_the_next_item: ("#[a::b::test]\nfn qualified() {}\n", 1, "qualified"),
        rit_rstest_attribute_marks_the_next_item: ("#[rstest]\nfn parameterized() {}\n", 1, "parameterized"),
        rit_multiline_test_attribute_marks_the_next_item: ("#[tokio::test(\n    flavor = \"current_thread\"\n)]\nfn multiline() {}\n", 3, "multiline"),
        rit_doc_comment_and_other_attribute_do_not_break_test_attribute_run: ("#[test]\n/// explanation\n#[allow(dead_code)]\nfn documented() {}\n", 3, "documented"),
    );
    rows!(cases, modules;
        rit_cfg_module_span_includes_attribute_and_closing_brace_lines: (
            "\n#[cfg(test)]\nmod t {\n    fn helper() {}\n}\n", &[(2, 5)],
        ),
        rit_cfg_test_with_comment_is_a_module_range: ("#[cfg(test /* c */)]\nmod checks {\n}\n", &[(1, 3)]),
        rit_cfg_test_on_out_of_line_module_has_no_range: ("#[cfg(test)]\nmod t;\n", &[]),
        rit_inner_cfg_test_attribute_has_no_module_range: ("#![cfg(test)]\nmod t {}\n", &[]),
        rit_compound_cfg_test_has_no_module_range: ("#[cfg(all(test, x))]\nmod t {}\n", &[]),
        rit_cfg_test_ranges_are_sorted_by_start_line: ("#[cfg(test)]\nmod first {}\n#[cfg(test)]\nmod second {}\n", &[(1, 2), (3, 4)]),
    );
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_attribute_on_previous_item_does_not_mark_next_item,
        rit_test_attribute_text_in_string_marks_nothing,
    );
    attributes(cases);
}
