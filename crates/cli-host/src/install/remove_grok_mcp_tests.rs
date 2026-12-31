// codechi:test zit
mod integration {
    use super::super::{
        harness::Harness, item_kind::ItemKind, manifest_item::ManifestItem,
        remove_grok_mcp::remove_grok_mcp, test_support::Fixture,
    };

    #[test]
    fn zit_removal_checks_the_recorded_command_and_uses_the_recorded_scope() {
        let ours = r#"[{"name":"ccting","command":"/ours"}]"#;
        for (case, stdout, scope, expected, note) in [
            ("absent", "", None, Err("cannot remove the ccting entry from Grok Build: grok is not on PATH"), ""),
            ("gone", r#"[{"name":"other"}]"#, None, Ok(true), "it is gone"),
            ("changed", r#"[{"name":"ccting","command":"other"}]"#, None, Ok(false), "changed since install"),
            ("default", ours, None, Ok(true), "removed"),
            ("unknown", r#"[{"name":"ccting"}]"#, None, Ok(false), "cannot verify"),
            ("nested", r#"[{"name":"ccting","args":["/other"]}]"#, None, Ok(false), "changed since install"),
            ("wrapped", r#"[{"name":"ccting","command":{"args":["/ours"]}}]"#, None, Ok(true), "removed"),
            ("url", r#"[{"name":"ccting","url":"https://example.org"}]"#, None, Ok(false), "changed since install"),
            ("scope", ours, Some("project"), Ok(true), "removed"),
            ("list", ours, None, Err("cannot list Grok Build's MCP servers: failed"), ""),
            ("remove", ours, None, Err("grok mcp remove failed: failed"), ""),
        ] {
            let mut f = Fixture::new();
            let mut calls = Vec::new();
            if case != "absent" {
                let grok = f.grok(stdout);
                calls.push(format!("{grok} mcp list --json"));
                match case {
                    "default" | "wrapped" | "remove" => calls.push(format!("{grok} mcp remove --scope user ccting")),
                    "scope" => calls.push(format!("{grok} mcp remove --scope project ccting")),
                    _ => {}
                }
                if matches!(case, "remove" | "list") { f.system.fails.push(calls.last().unwrap().clone()); }
            }
            let item = ManifestItem {
                harness: Some(Harness::Grok), scope: scope.map(str::to_owned), command: Some("/ours".into()),
                ..ManifestItem::new(ItemKind::Mcp, &f.home(".grok/config.toml"))
            };
            let mut out = Vec::new();
            let actual = remove_grok_mcp(&item, &f.system, f.env.path.as_deref(), &mut out);
            assert_eq!(actual, expected.map_err(str::to_owned), "{case}");
            assert_eq!(f.system.lines(), calls, "{case}");
            assert!(String::from_utf8(out).unwrap().contains(note), "{case}");
        }
    }
}
