use cli_host_manifest::{recorded_item, InstallManifest, ItemKind, ManifestItem};
use cli_install_data::McpWiring;
use std::path::Path;

#[test]
fn recorded_wiring_prefers_the_url_and_defaults_to_an_empty_command() {
    let path = Path::new("/config");
    let mut item = ManifestItem::new(ItemKind::Mcp, path);
    assert_eq!(item.wiring(), McpWiring::Stdio { command: String::new() });
    assert!(!item.created_file && !item.created_servers);
    assert!(item.target.is_none() && item.digest.is_none() && item.harness.is_none());
    item.command = Some("/bin/ccting".into());
    assert_eq!(item.wiring(), McpWiring::Stdio { command: "/bin/ccting".into() });
    item.url = Some("http://localhost:1234".into());
    assert_eq!(item.wiring(), McpWiring::Http { url: "http://localhost:1234".into() });
    let manifest = InstallManifest { path: "/manifest".into(), items: vec![item.clone()] };
    assert_eq!(recorded_item(&manifest, ItemKind::Mcp, path), Some(&item));
    assert_eq!(recorded_item(&manifest, ItemKind::Link, path), None);
    assert_eq!(recorded_item(&manifest, ItemKind::Mcp, Path::new("/other")), None);
}

#[test]
fn item_kind_names_are_stable_on_disk() {
    assert_eq!(ItemKind::ALL.map(ItemKind::name), ["binary", "link", "dir", "skill", "mcp", "service"]);
}
