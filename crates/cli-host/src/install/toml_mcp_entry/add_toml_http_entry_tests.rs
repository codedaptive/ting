// codechi:test zit
use super::{add_toml_http_entry::add_toml_http_entry, header::HEADER};

#[test]
fn zut_add_http_writes_url_and_env_headers_after_a_blank_line() {
    let headers = [("Ccting-Launch-Dir", "PWD"), ("Ccting-Tools", "CCTING_MCP_TOOLS")];
    let body = "url = \"http://127.0.0.1:4242/mcp\"\nenv_http_headers = { \"Ccting-Launch-Dir\" = \"PWD\", \"Ccting-Tools\" = \"CCTING_MCP_TOOLS\" }\n";
    let rows = [
        ("[other]\nx = 1\n", "[other]\nx = 1\n\n"),
        ("x = 1", "x = 1\n\n"),
        ("", ""),
    ];
    for (text, before) in rows {
        let expected = format!("{before}{HEADER}\n{body}");
        assert_eq!(add_toml_http_entry(text, "http://127.0.0.1:4242/mcp", &headers), expected, "{text:?}");
    }
    let escaped = add_toml_http_entry("", "u", &[("a\"b", "c\\d")]);
    assert_eq!(escaped, format!("{HEADER}\nurl = \"u\"\nenv_http_headers = {{ \"a\\\"b\" = \"c\\\\d\" }}\n"));
}
