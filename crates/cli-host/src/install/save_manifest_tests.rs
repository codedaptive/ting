// codechi:test rit
mod integration {
    use super::super::{harness::Harness, install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem, save_manifest::save_manifest};
    use serde_json::{json, Value};
    use shared::test_support::TempDir;
    use std::path::Path;

    #[test]
    fn zit_saves_digest_created_servers_and_url_only_when_present() {
        let t = TempDir::new("save-new-fields");
        let manifest = InstallManifest { path: t.join("install.json"), items: vec![
            ManifestItem { digest: Some("fnv1a64:af63dc4c8601ec8c".into()), ..ManifestItem::new(ItemKind::Skill, Path::new("/a")) },
            ManifestItem { created_servers: true, url: Some("http://127.0.0.1:4242/mcp".into()), ..ManifestItem::new(ItemKind::Mcp, Path::new("/b")) },
            ManifestItem::new(ItemKind::Binary, Path::new("/c")),
            ManifestItem { harness: Some(Harness::Grok), scope: Some("user".into()), ..ManifestItem::new(ItemKind::Mcp, Path::new("/d")) },
        ] };
        save_manifest(&manifest).unwrap();
        let loaded = super::super::load_manifest::load_manifest(&manifest.path).unwrap().unwrap();
        assert_eq!(loaded.items, manifest.items);
        let value: Value = serde_json::from_str(&std::fs::read_to_string(&manifest.path).unwrap()).unwrap();
        assert_eq!(value, json!({"items": [
            {"kind":"skill", "path":"/a", "digest":"fnv1a64:af63dc4c8601ec8c"},
            {"kind":"mcp", "path":"/b", "url":"http://127.0.0.1:4242/mcp", "created_servers":true},
            {"kind":"binary", "path":"/c"},
            {"kind":"mcp", "path":"/d", "harness":"grok", "scope":"user"}
        ]}));
    }

    #[test]
    fn zit_writes_items_with_only_the_fields_each_has() {
        let t = TempDir::new("save-manifest");
        let mcp = ManifestItem { harness: Some(Harness::Codex), command: Some("/b/ccting".into()), created_file: true, ..ManifestItem::new(ItemKind::Mcp, Path::new("/h/.codex/config.toml")) };
        let link = ManifestItem { target: Some("/b/ccting".into()), ..ManifestItem::new(ItemKind::Link, Path::new("/b/ts")) };
        let manifest = InstallManifest { path: t.join("state/ccting/install.json"), items: vec![ManifestItem::new(ItemKind::Dir, Path::new("/b")), link, mcp] };
        save_manifest(&manifest).unwrap();
        let text = std::fs::read_to_string(t.join("state/ccting/install.json")).unwrap();
        assert!(text.ends_with("}\n"));
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), json!({"items": [
            {"kind": "dir", "path": "/b"},
            {"kind": "link", "path": "/b/ts", "target": "/b/ccting"},
            {"kind": "mcp", "path": "/h/.codex/config.toml", "harness": "codex", "command": "/b/ccting", "created_file": true},
        ]}));
    }

    #[cfg(windows)]
    #[test]
    fn zit_a_missing_state_folder_is_created_owner_only_for_its_contents() {
        use host_lock::owner_only::{current_user_sid, path_owner_and_dacl};
        let t = TempDir::new("save-manifest-acl");
        let manifest = InstallManifest { path: t.join("state/install.json"), items: vec![] };
        save_manifest(&manifest).unwrap();
        let sid = current_user_sid().unwrap();
        let (owned_by_user, dacl) = path_owner_and_dacl(&t.join("state"));
        assert!(owned_by_user, "the owner is not the current user, {sid}");
        let expected = [
            format!("D:P(A;OICI;GA;;;{sid})"),
            format!("D:P(A;OICI;FA;;;{sid})"),
            format!("D:P(A;;FA;;;{sid})(A;OICIIO;GA;;;{sid})"),
        ];
        assert!(expected.contains(&dacl), "{dacl}");
    }
}
