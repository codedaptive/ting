// codechi:test zit
use super::{js_value_string, parse_json};

fn string_of(text: &str) -> String {
    let values = parse_json(&text.encode_utf16().collect::<Vec<u16>>(), false).unwrap();
    js_value_string(&values, values.len() - 1)
}

#[test]
fn writes_values_as_a_template_literal_does() {
    assert_eq!(string_of("\"Header\""), "Header");
    assert_eq!(string_of("5"), "5");
    assert_eq!(string_of("1.50"), "1.5");
    assert_eq!(string_of("1E21"), "1e+21");
    assert_eq!(string_of("true"), "true");
    assert_eq!(string_of("null"), "null");
    assert_eq!(string_of("{\"en\": \"x\"}"), "[object Object]");
}

#[test]
fn joins_arrays_with_commas_and_null_as_nothing() {
    assert_eq!(string_of("[1, \"a\", null, [2, [3]], [], {}]"), "1,a,,2,3,,[object Object]");
    assert_eq!(string_of("[[]]"), "");
    assert_eq!(string_of("[[[]], []]"), ",");
}

#[test]
fn a_lone_surrogate_is_written_as_the_replacement_character() {
    assert_eq!(string_of("\"a\\ud800\""), "a\u{fffd}");
}

#[test]
fn very_deep_arrays_do_not_overflow() {
    let deep = format!("{}1{}", "[".repeat(10_000), "]".repeat(10_000));
    assert_eq!(string_of(&deep), "");
    let shallow = format!("{}1{}", "[".repeat(100), "]".repeat(100));
    assert_eq!(string_of(&shallow), "1");
}
