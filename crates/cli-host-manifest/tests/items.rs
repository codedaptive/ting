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

#[test]
fn grok_ownership_requires_the_user_entry_and_no_path() {
    use cli_host_harness::Harness;
    use cli_host_manifest::{load_manifest, record_item};
    let dir = shared::test_support::TempDir::new("grok-record");
    let mut manifest = InstallManifest { path: dir.join("install.json"), items: vec![] };
    let grok = ManifestItem {
        harness: Some(Harness::Grok),
        ..ManifestItem::new(ItemKind::Mcp, Path::new(""))
    };
    assert!(grok.is_grok_mcp());
    assert!(!ManifestItem { kind: ItemKind::Skill, ..grok.clone() }.is_grok_mcp());
    assert!(!ManifestItem { harness: Some(Harness::Claude), ..grok.clone() }.is_grok_mcp());
    record_item(&mut manifest, grok.clone()).unwrap();
    record_item(&mut manifest, grok.clone()).unwrap();
    assert_eq!(load_manifest(&manifest.path).unwrap().unwrap().items, [grok]);
    let raw = std::fs::read_to_string(&manifest.path).unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&raw).unwrap(), serde_json::json!({
        "items":[{"kind":"mcp","harness":"grok","name":"ccting","scope":"user"}]
    }));
    for bad in [raw.replace("user", "project"), raw.replace("ccting", "other"),
                raw.replace("name", "path"), raw.replace("scope", "missing")] {
        std::fs::write(&manifest.path, bad).unwrap();
        assert!(load_manifest(&manifest.path).is_err());
    }
}
