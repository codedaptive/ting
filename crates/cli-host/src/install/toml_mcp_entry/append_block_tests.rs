// codechi:test zut
use super::append_block::append_block;

#[test]
fn zut_append_block_spacing() {
    let lines = ["command = \"x\"", "args = []"];
    // (text, expected)
    let rows = [
        ("", "[mcp_servers.ccting]\ncommand = \"x\"\nargs = []\n"),
        ("[a]\nk = 1", "[a]\nk = 1\n\n[mcp_servers.ccting]\ncommand = \"x\"\nargs = []\n"),
        ("[a]\nk = 1\n", "[a]\nk = 1\n\n[mcp_servers.ccting]\ncommand = \"x\"\nargs = []\n"),
    ];
    for (text, expected) in rows {
        assert_eq!(append_block(text, &lines), expected, "{text:?}");
    }
}
