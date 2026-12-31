// codechi:test zut
use super::add_toml_mcp_entry::add_toml_mcp_entry;

#[test]
fn zut_add_escapes_basic_string_and_separates_tables() {
    assert_eq!(add_toml_mcp_entry("[other]\nx = 1\n", "a\"b\\c"), "[other]\nx = 1\n\n[mcp_servers.ccting]\ncommand = \"a\\\"b\\\\c\"\nargs = [\"serve\", \"--mcp\"]\n");
}
