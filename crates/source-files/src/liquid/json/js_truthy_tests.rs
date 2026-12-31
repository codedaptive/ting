// codechi:test zit
use super::{js_truthy, parse_json};

fn truthy(text: &str) -> bool {
    let values = parse_json(&text.encode_utf16().collect::<Vec<u16>>(), false).unwrap();
    js_truthy(&values[values.len() - 1])
}

#[test]
fn reads_values_as_javascript_does() {
    for yes in ["\"a\"", "1", "-0.5", "true", "{}", "[]", "[0]"] {
        assert!(truthy(yes), "{yes}");
    }
    // `1e-400000` reads as 0 in JavaScript as in Rust.
    for no in ["\"\"", "0", "-0", "0.0e5", "1e-400000", "false", "null"] {
        assert!(!truthy(no), "{no}");
    }
}
