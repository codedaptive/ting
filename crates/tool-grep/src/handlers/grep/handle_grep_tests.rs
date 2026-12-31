// codechi:test rit
use super::handle_grep::handle_grep;
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Value};

#[test]
fn non_string_pattern_and_non_boolean_strict_are_success_guidance() {
    let p = TestProject::new("grep-handler-inputs", &[], false);
    for (args, expected) in [
        (
            json!({"pattern":42}),
            "grep needs a `pattern` string (a regex, or a literal with fixed: true).",
        ),
        (
            json!({"pattern":"x", "strict":"yes"}),
            "strict must be true or false.",
        ),
    ] {
        let Value::Object(args) = args else {
            panic!("not an object")
        };
        let result = handle_grep(&p.open(), &args, None);
        assert!(!result.is_error);
        assert_eq!(result.content[0].text, expected);
    }
}

#[test]
fn v8_pattern_error_is_success_shaped_and_suggests_fixed() {
    let p = TestProject::new("grep-handler-pattern", &[], false);
    let args = json!({"pattern":"(", "ignore_case":true});
    let result = handle_grep(&p.open(), args.as_object().unwrap(), None);
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, "invalid pattern \"(\": Invalid regular expression: /(/i: Unterminated group. Fix the regex, or pass fixed: true to search for it literally.");
}
