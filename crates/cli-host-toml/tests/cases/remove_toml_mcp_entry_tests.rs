const HEADER: &str = "[mcp_servers.ccting]";
use cli_host_toml::{add_toml_http_entry, add_toml_mcp_entry, remove_toml_mcp_entry};
use cli_host_manifest::McpWiring;

fn stdio(command: &str) -> McpWiring {
    McpWiring::Stdio { command: command.into() }
}

fn http(url: &str) -> McpWiring {
    McpWiring::Http { url: url.into() }
}

const HEADERS: [(&str, &str); 2] = [("Ccting-Launch-Dir", "PWD"), ("Ccting-Tools", "CCTING_MCP_TOOLS")];

#[test]
fn zut_remove_round_trips_the_http_block_and_refuses_a_foreign_url() {
    let ours = http("http://127.0.0.1:4242/mcp");
    for text in ["", "x = 1\n", "[other]\nx = 1\n"] {
        let added = add_toml_http_entry(text, "http://127.0.0.1:4242/mcp", &HEADERS);
        assert_eq!(remove_toml_mcp_entry(&added, &ours).as_deref(), Some(text), "{text:?}");
        assert_eq!(remove_toml_mcp_entry(&added, &http("http://127.0.0.1:9999/mcp")), None, "{text:?}");
        assert_eq!(remove_toml_mcp_entry(&added, &stdio("http://127.0.0.1:4242/mcp")), None, "{text:?}");
    }
    let stdio_block = format!("{HEADER}\ncommand = \"http://127.0.0.1:4242/mcp\"\n");
    assert_eq!(remove_toml_mcp_entry(&stdio_block, &ours), None);
}

#[test]
fn zut_remove_round_trips_input_and_preserves_following_table() {
    for text in ["", "x = 1\n", "x = 1\n\n", "[other]\nx = 1\n"] {
        let added = add_toml_mcp_entry(text, "/bin/ours");
        assert_eq!(remove_toml_mcp_entry(&added, &stdio("/bin/ours")).as_deref(), Some(text));
        let with_after = format!("{added}[after]\ny = 2\n");
        assert_eq!(remove_toml_mcp_entry(&with_after, &stdio("/bin/ours")), Some(format!("{text}[after]\ny = 2\n")));
    }
    // A text without its final newline gets one from add, which remove keeps.
    let added = add_toml_mcp_entry("x = 1", "/bin/ours");
    assert_eq!(added, "x = 1\n\n[mcp_servers.ccting]\ncommand = \"/bin/ours\"\nargs = [\"serve\", \"--mcp\"]\n");
    assert_eq!(remove_toml_mcp_entry(&added, &stdio("/bin/ours")).as_deref(), Some("x = 1\n"));
    assert_eq!(add_toml_mcp_entry("x = 1\n\n", "/c"), "x = 1\n\n\n[mcp_servers.ccting]\ncommand = \"/c\"\nargs = [\"serve\", \"--mcp\"]\n");
}

#[test]
fn foreign_entries_subtables_and_embedded_commands_are_preserved() {
    let text = add_toml_mcp_entry("", "/foreign");
    assert_eq!(remove_toml_mcp_entry(&text, &stdio("/ours")), None);
    assert_eq!(remove_toml_mcp_entry("[other]\nx = 1\n", &stdio("/ours")), None);
    assert_eq!(remove_toml_mcp_entry("[mcp_servers.ccting.env]\ncommand = \"/ours\"\n", &stdio("/ours")), None);
    assert_eq!(remove_toml_mcp_entry("[mcp_servers.\"ccting\"]\ncommand = \"/foreign\"\n", &stdio("/ours")), None);
    let text = "[other]\nnote = \"\"\"\n[mcp_servers.ccting]\ncommand = \"/ours\"\n\"\"\"\n";
    assert_eq!(remove_toml_mcp_entry(text, &stdio("/ours")), None);
    let text = "[mcp_servers.ccting]\ncommand = \"/foreign\"\nnote = '''\ncommand = \"/ours\"\n'''\n";
    assert_eq!(remove_toml_mcp_entry(text, &stdio("/ours")), None);
}

#[test]
fn comments_and_quotes_do_not_change_the_owned_header() {
    let text = "before = 1\n[mcp_servers.ccting] # mine\ncommand = \"/ours\"\n[after]\nx = 1\n";
    assert_eq!(remove_toml_mcp_entry(text, &stdio("/ours")).as_deref(), Some("before = 1\n[after]\nx = 1\n"));
    let text = "[mcp_servers.\"ccting\"]\ncommand = \"/ours\"\n[after]\nx = 1\n";
    assert_eq!(remove_toml_mcp_entry(text, &stdio("/ours")).as_deref(), Some("[after]\nx = 1\n"));
}

#[test]
fn multiline_values_are_removed_with_their_table() {
    let text = "[mcp_servers.ccting]\ncommand = \"/ours\"\nargs = [\n  [\"x\"],\n]\n[after]\nx = 1\n";
    assert_eq!(remove_toml_mcp_entry(text, &stdio("/ours")).as_deref(), Some("[after]\nx = 1\n"));
    let text = "x = 1\n\n[mcp_servers.ccting]\ncommand = \"/ours\"\nnote = \"\"\"\n[x]\n\"\"\"\n[after]\ny = 2\n";
    assert_eq!(remove_toml_mcp_entry(text, &stdio("/ours")).as_deref(), Some("x = 1\n[after]\ny = 2\n"));
}
