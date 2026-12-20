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
            ("absent", "", false, Ok(false), "not on PATH"),
            ("empty", "[]", false, Ok(true), "user scope"),
            ("foreign", listed, false, Ok(false), "did not write"),
            ("changed", r#"[{"name":"ccting","command":"other"}]"#, true, Ok(false), "did not write"),
            ("url", r#"[{"name":"ccting","url":"https://example.org"}]"#, true, Ok(false), "did not write"),
            ("again", listed, true, Ok(true), "user scope"),
            ("unknown", r#"[{"name":"ccting"}]"#, true, Ok(false), "cannot verify"),
            ("add", "[]", false, Err("grok mcp add failed: failed"), ""),
            ("list", "[]", false, Err("cannot list Grok Build's MCP servers: failed"), ""),
            ("invalid", "{}", false, Err("cannot read"), ""),
        ] {
            let mut f = Fixture::new();
            let mut calls = Vec::new();
            if case != "absent" {
                let grok = f.grok(stdout);
                calls.push(format!("{grok} mcp list --json"));
                if matches!(case, "empty" | "add") {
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
            let mut manifest = InstallManifest { path: f.state("install.json"), items: vec![item.clone(); usize::from(recorded)] };
            let mut out = Vec::new();
            let actual = wire_grok_mcp(&f.env, Path::new("/ours"), &mut manifest, &mut out);
            match result {
                Ok(wrote) => assert_eq!(actual, Ok(wrote), "{case}"),
                Err(prefix) => assert!(actual.unwrap_err().starts_with(prefix), "{case}"),
            }
            assert!(String::from_utf8(out).unwrap().contains(note), "{case}");
            assert_eq!(f.system.lines(), calls, "{case}");
            assert_eq!(manifest.items, vec![item; usize::from(recorded || result == Ok(true))], "{case}");
            assert_eq!(manifest.path.is_file(), result == Ok(true), "{case}");
            assert!(!f.home(".grok/config.toml").exists());
        }
    }
}
