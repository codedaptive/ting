// codechi:test rit
mod integration {
    use super::super::{
        harness::Harness, item_kind::ItemKind, json_mcp_entry::NAME, manifest_item::ManifestItem,
        remove_mcp_entry::remove_mcp_entry, toml_mcp_entry::add_toml_http_entry,
    };
    use shared::test_support::TempDir;
    use std::path::Path;

    fn item(path: &Path, harness: Harness, created_file: bool) -> ManifestItem {
        ManifestItem { harness: Some(harness), command: Some("/b/ccting".into()), created_file, ..ManifestItem::new(ItemKind::Mcp, path) }
    }

    #[test]
    fn zit_removes_created_empty_servers_and_preserves_other_keys() {
        let t = TempDir::new("remove-created-servers");
        let path = t.join("config.json");
        std::fs::write(&path, r#"{"zeta":1,"mcpServers":{"ccting":{"command":"/b/ccting"}},"alpha":2}"#).unwrap();
        let item = ManifestItem { created_servers: true, ..item(&path, Harness::Claude, false) };
        remove_mcp_entry(&item, &mut Vec::new()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&text).unwrap(), serde_json::json!({"zeta":1,"alpha":2}));
        assert!(text.find("zeta").unwrap() < text.find("alpha").unwrap(), "{text}");
    }

    #[test]
    fn zit_deletes_a_created_file_left_empty_and_keeps_others() {
        let t = TempDir::new("remove-mcp");
        let entry = "{\"mcpServers\":{\"ccting\":{\"command\":\"/b/ccting\"}}}";
        let mut out = Vec::new();
        std::fs::write(t.join("created.json"), entry).unwrap();
        remove_mcp_entry(&item(&t.join("created.json"), Harness::Cursor, true), &mut out).unwrap();
        assert!(!t.join("created.json").exists());
        std::fs::write(t.join("theirs.json"), entry).unwrap();
        remove_mcp_entry(&item(&t.join("theirs.json"), Harness::Claude, false), &mut out).unwrap();
        assert_eq!(std::fs::read_to_string(t.join("theirs.json")).unwrap(), "{\n  \"mcpServers\": {}\n}\n");
        let toml = "[mcp_servers.ccting]\ncommand = \"/b/ccting\"\nargs = [\"serve\", \"--mcp\"]\n";
        std::fs::write(t.join("config.toml"), toml).unwrap();
        remove_mcp_entry(&item(&t.join("config.toml"), Harness::Codex, true), &mut out).unwrap();
        assert!(!t.join("config.toml").exists());
        let changed = toml.replace("/b/ccting", "/foreign");
        std::fs::write(t.join("changed.toml"), &changed).unwrap();
        remove_mcp_entry(&item(&t.join("changed.toml"), Harness::Codex, true), &mut out).unwrap();
        assert_eq!(std::fs::read_to_string(t.join("changed.toml")).unwrap(), changed);
        assert!(String::from_utf8(out).unwrap().contains("changed since install"));
    }

    #[test]
    fn zit_an_http_record_removes_only_the_entry_with_its_url() {
        let t = TempDir::new("remove-mcp-http");
        let http = |path: &Path, harness| ManifestItem {
            harness: Some(harness),
            url: Some("http://127.0.0.1:4242/mcp".into()),
            ..ManifestItem::new(ItemKind::Mcp, path)
        };
        let mut out = Vec::new();
        for (name, url, removed) in [("ours.json", "http://127.0.0.1:4242/mcp", true), ("foreign.json", "http://127.0.0.1:9999/mcp", false)] {
            let mut config = serde_json::json!({"mcpServers": {}});
            config["mcpServers"][NAME] = serde_json::json!({"type": "http", "url": url, "headers": {}});
            std::fs::write(t.join(name), config.to_string()).unwrap();
            remove_mcp_entry(&http(&t.join(name), Harness::Claude), &mut out).unwrap();
            let left = std::fs::read_to_string(t.join(name)).unwrap();
            let expected = if removed { "{\n  \"mcpServers\": {}\n}\n".to_owned() } else { config.to_string() };
            assert_eq!(left, expected, "{name}");
        }
        let toml = add_toml_http_entry("model = \"o3\"\n", "http://127.0.0.1:4242/mcp", &[("Ccting-Launch-Dir", "PWD")]);
        std::fs::write(t.join("config.toml"), &toml).unwrap();
        remove_mcp_entry(&http(&t.join("config.toml"), Harness::Codex), &mut out).unwrap();
        assert_eq!(std::fs::read_to_string(t.join("config.toml")).unwrap(), "model = \"o3\"\n");
    }
}
