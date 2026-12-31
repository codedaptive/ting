// codechi:test zut
use super::key_line::key_line;

fn line(keys: &[&str], value: &'static str) -> Option<(Vec<String>, &'static str)> {
    Some((keys.iter().map(|k| (*k).to_owned()).collect(), value))
}

#[test]
fn zut_key_and_trimmed_value() {
    assert_eq!(key_line("  ccting = { command = \"x\" }  "), line(&["ccting"], "{ command = \"x\" }"));
    assert_eq!(key_line("mcp_servers . \"ccting\".command=\"x\""), line(&["mcp_servers", "ccting", "command"], "\"x\""));
}

#[test]
fn zut_not_a_key_line() {
    for text in ["", "   ", "# ccting = 1", "[mcp_servers]", "\"a\",", "ccting", "]"] {
        assert_eq!(key_line(text), None, "{text:?}");
    }
}
