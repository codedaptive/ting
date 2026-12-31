// codechi:test rit
mod integration {
    use super::super::{
        harness::Harness, install_env::InstallEnv, install_harness::install_harness, install_location::InstallLocation,
        install_manifest::InstallManifest, install_mode::InstallMode, test_support::test_env,
    };
    use shared::test_support::TempDir;

    #[test]
    fn zit_mode_decides_the_steps_and_a_failed_step_does_not_stop_the_other() {
        let t = TempDir::new("install-harness");
        let env = test_env(t.join("home"), t.join("project"), t.join("exe"));
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let mut out = Vec::new();
        let (errors, http) = install_harness(&env, Harness::Codex, (InstallMode::Mcp, InstallLocation::Global), &t.join("bin/ours"), None, &mut manifest, &mut out);
        assert!(errors.is_empty() && !http);
        assert!(t.join("home/.codex/config.toml").exists() && !t.join("home/.agents").exists());
        std::fs::write(t.join("home/.claude.json"), "[]").unwrap();
        let (errors, http) = install_harness(&env, Harness::Claude, (InstallMode::Both, InstallLocation::Global), &t.join("bin/ours"), Some(4242), &mut manifest, &mut out);
        assert_eq!((errors.len(), http), (1, false));
        assert!(t.join("home/.claude/skills/ccting/SKILL.md").exists());
        assert_eq!(std::fs::read_to_string(t.join("home/.claude.json")).unwrap(), "[]");
    }

    #[test]
    fn zit_a_port_wires_http_for_a_harness_with_headers_and_stdio_otherwise() {
        let mut f = super::super::test_support::Fixture::new();
        let grok = f.grok("[]");
        let t = &f.temp;
        let env = f.env;
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let mode = (InstallMode::Mcp, InstallLocation::Global);
        let ours = t.join("bin/ccting");
        let rows = [
            (Harness::Grok, Some(4242), (None, Some(ours.display().to_string())), false),
            (Harness::Claude, Some(4242), (Some("http://127.0.0.1:4242/mcp".to_owned()), None), true),
            (Harness::Codex, Some(4242), (Some("http://127.0.0.1:4242/mcp".to_owned()), None), true),
        ];
        for (harness, port, recorded, expected) in rows {
            let (errors, http) = install_harness(&env, harness, mode, &ours, port, &mut manifest, &mut Vec::new());
            assert_eq!((errors, http), (Vec::<String>::new(), expected), "{harness:?}");
            let item = manifest.items.last().unwrap();
            assert_eq!((item.url.clone(), item.command.clone()), recorded, "{harness:?}");
        }
        assert_eq!(f.system.lines(), [format!("{grok} mcp list --json"),
            format!("{grok} mcp add --scope user ccting -- {} serve --mcp", ours.display())]);
        let mut foreign = serde_json::json!({});
        foreign["mcpServers"][super::super::json_mcp_entry::NAME] = serde_json::json!({"command": "/foreign"});
        let other = InstallEnv { home: t.join("other"), ..env };
        std::fs::create_dir_all(t.join("other")).unwrap();
        std::fs::write(t.join("other/.claude.json"), foreign.to_string()).unwrap();
        let (errors, http) = install_harness(&other, Harness::Claude, mode, &ours, Some(4242), &mut manifest, &mut Vec::new());
        assert_eq!((errors, http), (Vec::<String>::new(), false));
    }
}
