// codechi:test zut
use super::key_path::key_path;

fn path(keys: &[&str], rest: &'static str) -> Option<(Vec<String>, &'static str)> {
    Some((keys.iter().map(|k| (*k).to_owned()).collect(), rest))
}

#[test]
fn zut_bare_dotted_key_and_its_rest() {
    assert_eq!(key_path("mcp_servers.ccting]"), path(&["mcp_servers", "ccting"], "]"));
    assert_eq!(key_path("a-b_9 = 1"), path(&["a-b_9"], "= 1"));
}

#[test]
fn zut_whitespace_around_keys_and_dots_is_skipped() {
    assert_eq!(key_path("  mcp_servers . ccting  ] # x"), path(&["mcp_servers", "ccting"], "] # x"));
}

#[test]
fn zut_basic_and_literal_string_keys() {
    assert_eq!(key_path("\"mcp_servers\".'ccting'.\"a.b\"]"), path(&["mcp_servers", "ccting", "a.b"], "]"));
    assert_eq!(key_path("'a\\b' ="), path(&["a\\b"], "="));
}

#[test]
fn zut_basic_string_escapes() {
    assert_eq!(key_path(r#""a\"b\\c" ="#), path(&["a\"b\\c"], "="));
    assert_eq!(key_path(r#""a\nb" ="#), path(&["a\nb"], "="));
    assert_eq!(key_path(r#""\b\t\n\f\r" ="#), path(&["\u{8}\t\n\u{c}\r"], "="));
}

#[test]
fn zut_basic_string_unicode_escapes() {
    assert_eq!(key_path(r#""\u0063cting"]"#), path(&["ccting"], "]"));
    assert_eq!(key_path(r#""\U00000063cting"]"#), path(&["ccting"], "]"));
    assert_eq!(key_path(r#""\U0001F600" ="#), path(&["\u{1F600}"], "="));
}

#[test]
fn zut_invalid_escape_is_no_key() {
    for text in [r#""\q" ="#, r#""\u12" ="#, r#""\u00zz" ="#, r#""\uD800" ="#, r#""\U00110000" ="#, r#""\U0063" ="#] {
        assert_eq!(key_path(text), None, "{text:?}");
    }
}

#[test]
fn zut_no_key_at_the_start() {
    for text in ["", "  ", "= 1", "# c", "\"open", "'open", "a.", "a. = 1", "[a]"] {
        assert_eq!(key_path(text), None, "{text:?}");
    }
}
