// codechi:test rit
mod integration {
    use super::super::{harness::Harness, item_kind::ItemKind, load_manifest::load_manifest};
    use shared::test_support::TempDir;
    use std::path::PathBuf;

    #[test]
    fn zit_reads_digest_created_servers_and_url_with_defaults() {
        let t = TempDir::new("manifest-fields");
        let path = t.join("install.json");
        std::fs::write(&path, r#"{"items":[{"kind":"skill","path":"/a","digest":"fnv1a64:af63dc4c8601ec8c"},{"kind":"mcp","path":"/b","created_servers":true,"url":"http://127.0.0.1:4242/mcp"},{"kind":"binary","path":"/c"}]}"#).unwrap();
        let m = load_manifest(&path).unwrap().unwrap();
        assert_eq!(m.items[0].digest.as_deref(), Some("fnv1a64:af63dc4c8601ec8c"));
        assert!(m.items[1].created_servers);
        assert_eq!(m.items[1].url.as_deref(), Some("http://127.0.0.1:4242/mcp"));
        assert_eq!(m.items[2].url, None);
        assert_eq!(m.items[2].digest, None);
        assert!(!m.items[2].created_servers);
    }

    #[test]
    fn zit_reads_items_and_tells_missing_from_unreadable() {
        let t = TempDir::new("load-manifest");
        let path = t.join("install.json");
        assert!(load_manifest(&path).unwrap().is_none());
        let text = r#"{"items":[{"kind":"link","path":"/b/ts","target":"/b/ccting"},{"kind":"mcp","path":"/h/.claude.json","harness":"claude","command":"/b/ccting","created_file":true}]}"#;
        std::fs::write(&path, text).unwrap();
        let manifest = load_manifest(&path).unwrap().unwrap();
        assert_eq!(manifest.path, path);
        assert_eq!(manifest.items.len(), 2);
        assert_eq!((manifest.items[0].kind, manifest.items[0].target.clone()), (ItemKind::Link, Some(PathBuf::from("/b/ccting"))));
        assert!(!manifest.items[0].created_file);
        let mcp = &manifest.items[1];
        assert_eq!((mcp.kind, mcp.harness, mcp.command.as_deref(), mcp.created_file), (ItemKind::Mcp, Some(Harness::Claude), Some("/b/ccting"), true));
        std::fs::write(&path, r#"{"items":[{"kind":"skill","path":"/a","harness":"cursor"},{"kind":"mcp","path":"/b","harness":"cursor"}]}"#).unwrap();
        let retired = load_manifest(&path).unwrap().unwrap();
        assert_eq!(retired.items.len(), 2);
        assert!(retired.items.iter().all(|item| item.harness.is_none()));
        for bad in [r#"{"items":[{"kind":"skill","path":"/a","harness":"bogus"}]}"#, "not json", "{}", r#"{"items":[{"kind":"other","path":"/x"}]}"#, r#"{"items":[{"kind":"skill"}]}"#] {
            std::fs::write(&path, bad).unwrap();
            assert_eq!(load_manifest(&path).err().unwrap(), format!("{} is not an install manifest", path.display()));
        }
    }
}
