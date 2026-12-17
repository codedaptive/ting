// codechi:test zit
use super::{item_kind::ItemKind, manifest_item::ManifestItem, mcp_wiring::McpWiring};
use std::path::Path;

#[test]
fn zut_the_url_names_http_else_the_command_names_stdio() {
    // (url, command, expected)
    let rows = [
        (Some("http://127.0.0.1:4242/mcp"), None, McpWiring::Http { url: "http://127.0.0.1:4242/mcp".into() }),
        (None, Some("/b/ccting"), McpWiring::Stdio { command: "/b/ccting".into() }),
        (None, None, McpWiring::Stdio { command: String::new() }),
    ];
    for (url, command, expected) in rows {
        let item = ManifestItem {
            url: url.map(str::to_owned),
            command: command.map(str::to_owned),
            ..ManifestItem::new(ItemKind::Mcp, Path::new("/h/.claude.json"))
        };
        assert_eq!(McpWiring::of_item(&item), expected, "{url:?} {command:?}");
    }
}
