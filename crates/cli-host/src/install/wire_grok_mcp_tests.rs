// codechi:test zit
mod integration {
    use super::super::{
        harness::Harness, install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem,
        test_support::Fixture, wire_grok_mcp::wire_grok_mcp,
    };
    use std::path::Path;

    #[test]
    fn zit_only_add_and_record_a_missing_or_owned_server() {
        let listed = r#"[{"name":"ccting","command":"/ours"}]"#;
        for (case, stdout, recorded, result, note) in [
            ("absent", "", None, Ok(false), "not on PATH"),
            ("empty", "[]", None, Ok(true), "user scope"),
            ("foreign", listed, None, Ok(false), "did not write"),
            ("changed", r#"[{"name":"ccting","command":"other"}]"#, Some("/ours"), Ok(false), "did not write"),
            ("url", r#"[{"name":"ccting","url":"https://example.org"}]"#, Some("/ours"), Ok(false), "did not write"),
            ("again", listed, Some("/ours"), Ok(true), "user scope"),
            ("moved", r#"[{"name":"ccting","command":"/old"}]"#, Some("/old"), Ok(true), "user scope"),
            ("unknown", r#"[{"name":"ccting"}]"#, Some("/ours"), Ok(false), "cannot verify"),
            ("add", "[]", None, Err("grok mcp add failed: failed"), ""),
            ("list", "[]", None, Err("cannot list Grok Build's MCP servers: failed"), ""),
            ("invalid", "{}", None, Err("cannot read"), ""),
        ] {
            let mut f = Fixture::new();
            let mut calls = Vec::new();
            if case != "absent" {
                let grok = f.grok(stdout);
                calls.push(format!("{grok} mcp list --json"));
                if matches!(case, "empty" | "add" | "moved") {
                    calls.push(format!("{grok} mcp add --scope user ccting -- /ours serve --mcp"));
                }
                if matches!(case, "add" | "list") {
                    f.system.fails.push(calls.last().unwrap().clone());
                    f.env.system = Box::new(f.system.clone());
                }
            }
            let item = ManifestItem {
                harness: Some(Harness::Grok), scope: Some("user".into()), command: Some("/ours".into()),
                ..ManifestItem::new(ItemKind::Mcp, &f.home(".grok/config.toml"))
            };
            let old_item = recorded.map(|command| ManifestItem { command: Some(command.into()), ..item.clone() });
            let mut manifest = InstallManifest { path: f.state("install.json"), items: old_item.clone().into_iter().collect() };
            let mut out = Vec::new();
            let actual = wire_grok_mcp(&f.env, Path::new("/ours"), &mut manifest, &mut out);
            match result {
                Ok(wrote) => assert_eq!(actual, Ok(wrote), "{case}"),
                Err(prefix) => assert!(actual.unwrap_err().starts_with(prefix), "{case}"),
            }
            assert!(String::from_utf8(out).unwrap().contains(note), "{case}");
            assert_eq!(f.system.lines(), calls, "{case}");
            let expected_items = if result == Ok(true) { vec![item] } else { old_item.into_iter().collect() };
            assert_eq!(manifest.items, expected_items, "{case}");
            assert_eq!(manifest.path.is_file(), result == Ok(true), "{case}");
            assert!(!f.home(".grok/config.toml").exists());
        }
    }
}
