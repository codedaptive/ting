// codechi:test zut
use super::string_line::string_line;

#[test]
fn zut_value_is_a_toml_basic_string() {
    let rows = [
        ("command", "/home/u/.local/bin/ccting", r#"command = "/home/u/.local/bin/ccting""#),
        ("url", "http://127.0.0.1:4242/mcp", r#"url = "http://127.0.0.1:4242/mcp""#),
    ];
    for (key, value, expected) in rows {
        assert_eq!(string_line(key, value), expected, "{value:?}");
    }
}
