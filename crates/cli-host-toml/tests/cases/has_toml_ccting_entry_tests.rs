use cli_host_toml::has_toml_ccting_entry;

#[test]
fn zut_detects_only_trimmed_ccting_table_header() {
    assert!(has_toml_ccting_entry("  [mcp_servers.ccting]  \ncommand = \"x\"\n"));
    assert!(!has_toml_ccting_entry("# [mcp_servers.ccting]\n[mcp_servers.other]\n"));
}

#[test]
fn quoted_dotted_and_inline_entries_are_already_owned() {
    for config in [
        "[mcp_servers.ccting] # mine\n",
        "[ mcp_servers . \"ccting\" ]\n",
        "[\"mcp_servers\".'ccting']\n",
        "[mcp_servers.ccting.env]\n",
        "mcp_servers.ccting.command = \"x\"\n",
        "[mcp_servers]\nccting = { command = \"x\" }\n",
        "[mcp_servers]\nccting.command = \"x\"\n",
        "mcp_servers = { other = {} }\n",
        "[mcp_servers]\nx = [\n  [\"a\"],\n]\nccting = { command = \"foreign\" }\n",
        "[mcp_servers]\ns = '''\n[x]\n'''\nccting = {command = \"f\"}\n",
        "[mcp_servers.\"\\U00000063cting\"]\n",
        "[\"mcp_servers\".\"\\u0063cting\"]\n",
    ] {
        assert!(has_toml_ccting_entry(config), "{config}");
    }
}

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

#[test]
fn malformed_quoted_keys_do_not_name_an_entry() {
    for escape in [r"\q", r"\u12", r"\u00zz", r"\uD800", r"\U00110000", r"\U0063"] {
        let text = format!(r#"[mcp_servers."{escape}cting"]"#);
        assert!(!has_toml_ccting_entry(&text), "{escape}");
    }
}
