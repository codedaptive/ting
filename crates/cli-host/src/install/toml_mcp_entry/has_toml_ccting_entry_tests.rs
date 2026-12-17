// codechi:test zut
use super::has_toml_ccting_entry::has_toml_ccting_entry;

#[test]
fn zut_detects_only_trimmed_ccting_table_header() {
    assert!(has_toml_ccting_entry("  [mcp_servers.ccting]  \ncommand = \"x\"\n"));
    assert!(!has_toml_ccting_entry("# [mcp_servers.ccting]\n[mcp_servers.other]\n"));
}

macro_rules! detects {
    ($name:ident, $text:expr) => {
        #[test]
        fn $name() { assert!(has_toml_ccting_entry($text), "{}", $text); }
    };
}

detects!(zut_header_comment, "[mcp_servers.ccting] # mine\n");
detects!(zut_header_whitespace_quoted, "[ mcp_servers . \"ccting\" ]\n");
detects!(zut_header_quoted_keys, "[\"mcp_servers\".'ccting']\n");
detects!(zut_subtable, "[mcp_servers.ccting.env]\n");
detects!(zut_root_dotted_key, "mcp_servers.ccting.command = \"x\"\n");
detects!(zut_table_inline_entry, "[mcp_servers]\nccting = { command = \"x\" }\n");
detects!(zut_table_dotted_key, "[mcp_servers]\nccting.command = \"x\"\n");
detects!(zut_root_inline_table, "mcp_servers = { other = {} }\n");
detects!(zut_after_multiline_array, "[mcp_servers]\nx = [\n  [\"a\"],\n]\nccting = { command = \"foreign\" }\n");
detects!(zut_after_multiline_literal_string, "[mcp_servers]\ns = '''\n[x]\n'''\nccting = {command = \"f\"}\n");
detects!(zut_header_unicode_escapes, "[mcp_servers.\"\\U00000063cting\"]\n");
detects!(zut_header_short_unicode_escape, "[\"mcp_servers\".\"\\u0063cting\"]\n");

#[test]
fn zut_unrelated_toml_is_not_an_entry() {
    for text in [
        "# [mcp_servers.ccting]\n", "[mcp_servers.ccting_other]\n", "[mcp_servers.other]\n",
        "[other.ccting]\n", "[[mcp_servers.ccting]]\n", "[other]\nccting = \"x\"\n",
        "note = \"[mcp_servers.ccting]\"\n", "[other]\nnote = \"\"\"\n[mcp_servers.ccting]\n\"\"\"\n",
    ] {
        assert!(!has_toml_ccting_entry(text), "{text}");
    }
}
