// codechi:test rit
use ::tool_orphans::parse::{parse_rust, LineSpan};

#[test]
fn rit_cfg_module_span_includes_attribute_and_closing_brace_lines() {
    let parsed = parse_rust("\n#[cfg(test)]\nmod t {\n    fn helper() {}\n}\n").unwrap();
    assert_eq!(parsed.cfg_test, vec![LineSpan { start: 2, end: 5 }]);
}
