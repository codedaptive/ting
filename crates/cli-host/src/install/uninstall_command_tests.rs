// codechi:test rit
mod integration {
    use super::super::test_support::{read, Fixture};
    use serde_json::{json, Value};
    use shared::PROGRAM_NAME;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    fn bin(name: &str) -> String { format!(".local/bin/{name}") }

    #[cfg(unix)]
    /// Makes `~/.local/bin/<name>` a link to the placed binary and records it as a link item in the manifest.
    fn record_link(f: &Fixture, name: &str) {
        let (link, binary) = (f.home(&bin(name)), f.home(&bin(PROGRAM_NAME)));
        std::os::unix::fs::symlink(&binary, &link).unwrap();
        let mut manifest: Value = serde_json::from_str(&read(f.home(".local/state/ccting/install.json"))).unwrap();
        manifest["items"].as_array_mut().unwrap().push(json!({"kind": "link", "path": link, "target": binary}));
        f.write(".local/state/ccting/install.json", &manifest.to_string());
    }

    #[test]
    fn removes_retired_cursor_items_from_an_old_manifest() {
        let f = Fixture::new();
        let skill = ".cursor/skills/ccting/SKILL.md";
        let config = ".cursor/mcp.json";
        f.write(skill, "x");
        f.write(config, r#"{"mcpServers":{"ccting":{"command":"/ours","args":["serve","--mcp"]}}}"#);
        f.write(".local/state/ccting/install.json", &json!({"items":[
            {"kind":"skill","harness":"cursor","path":f.home(skill),"digest":"fnv1a64:af63f54c86021707"},
            {"kind":"mcp","harness":"cursor","path":f.home(config),"command":"/ours","created_file":true}
        ]}).to_string());
        assert_eq!(f.uninstall(&[]).0, 0);
        assert!(!f.home(skill).exists());
        assert!(!f.home(config).exists());
    }

    #[test]
    fn keeps_grok_record_until_the_runner_can_remove_it() {
        let mut f = Fixture::new();
        f.write(".local/state/ccting/install.json", &json!({"items":[
            {"kind":"mcp","harness":"grok","path":f.home(".grok/config.toml"),"scope":"user","command":"/ours"}
        ]}).to_string());
        assert_eq!(f.uninstall(&[]).0, 1);
        let grok = f.grok(r#"[{"name":"ccting","command":"/ours"}]"#);
        assert_eq!(f.uninstall(&[]).0, 0);
        assert_eq!(f.system.lines(), [format!("{grok} mcp list --json"), format!("{grok} mcp remove --scope user ccting")]);
        assert!(!f.state("install.json").exists());
    }

    #[test]
    fn zit_removes_only_the_servers_object_install_created() {
        for (before, expected) in [
            (r#"{"zeta":1,"alpha":2}"#, r#"{"zeta":1,"alpha":2}"#),
            (r#"{"zeta":1,"mcpServers":{},"alpha":2}"#, r#"{"zeta":1,"mcpServers":{},"alpha":2}"#),
        ] {
            let f = Fixture::new();
            f.dir(".claude");
            f.write(".claude.json", before);
            assert_eq!(f.install(&["-y", "--target", "claude", "--mode", "mcp"], "").0, 0);
            assert_eq!(f.uninstall(&["-y"]).0, 0);
            let raw = read(f.home(".claude.json"));
            assert_eq!(serde_json::from_str::<Value>(&raw).unwrap(), serde_json::from_str::<Value>(expected).unwrap());
            assert!(raw.find("zeta").unwrap() < raw.find("alpha").unwrap(), "{raw}");
        }
    }

    #[test]
    fn zit_uninstall_retains_an_item_it_cannot_look_at() {
        // A path under a regular file fails with ENOTDIR for every uid, root included: not NotFound.
        let f = Fixture::new();
        f.write("file", "x");
        let path = f.home("file").join("binary");
        f.write(".local/state/ccting/install.json", &json!({"items": [{"kind":"binary", "path": path}]}).to_string());
        let (code, _, _) = f.uninstall(&["-y"]);
        assert_eq!(code, 1);
        let manifest: Value = serde_json::from_str(&read(f.home(".local/state/ccting/install.json"))).unwrap();
        assert_eq!(manifest["items"][0]["path"], path.to_str().unwrap());
        assert_eq!(read(f.home("file")), "x");
    }

    #[cfg(unix)]
    #[test]
    fn zit_uninstall_removes_only_placed_items_and_preserves_config() {
        let f = Fixture::new(); f.dir(".claude"); f.dir(".codex"); f.dir(".grok");
        f.write(".claude/skills/other/keep", "keep");
        f.write(".local/state/ccting/other", "state");
        let claude = "{\"keep\":1,\"mcpServers\":{\"other\":{\"command\":\"other\"}}}";
        let codex = "[other]\nvalue = 1\n";
        f.write(".claude.json", claude); f.write(".codex/config.toml", codex);
        assert_eq!(f.install(&["-y"], "").0, 0);
        record_link(&f, "recorded-link");
        assert_eq!(f.uninstall(&["-y"]).0, 0);
        for path in [bin(PROGRAM_NAME).as_str(), bin("recorded-link").as_str(), ".claude/skills/ccting/SKILL.md", ".agents/skills/ccting/SKILL.md", ".grok/skills/ccting/SKILL.md", ".local/state/ccting/install.json"] {
            assert!(std::fs::symlink_metadata(f.home(path)).is_err(), "still present: {path}");
        }
        assert_eq!(serde_json::from_str::<Value>(&read(f.home(".claude.json"))).unwrap(), serde_json::from_str::<Value>(claude).unwrap());
        assert_eq!(read(f.home(".codex/config.toml")), codex);
        assert!(f.home(".claude").is_dir());
        assert_eq!(read(f.home(".claude/skills/other/keep")), "keep");
        assert_eq!(read(f.home(".local/state/ccting/other")), "state");
    }

    #[cfg(unix)]
    #[test]
    fn zit_uninstall_preserves_changed_entries_and_links() {
        let f = Fixture::new(); f.dir(".claude");
        assert_eq!(f.install(&["-y"], "").0, 0);
        let mut config: Value = serde_json::from_str(&read(f.home(".claude.json"))).unwrap();
        config["mcpServers"]["ccting"] = json!({"command":"/foreign", "args":["serve", "--mcp"]});
        f.write(".claude.json", &serde_json::to_string(&config).unwrap());
        record_link(&f, "recorded-link");
        std::fs::remove_file(f.home(&bin("recorded-link"))).unwrap();
        f.write(&bin("recorded-link"), "replacement");
        let (code, out, _) = f.uninstall(&["-y"]);
        assert_eq!(code, 0);
        assert_eq!(read(f.home(&bin("recorded-link"))), "replacement");
        assert_eq!(serde_json::from_str::<Value>(&read(f.home(".claude.json"))).unwrap()["mcpServers"]["ccting"]["command"], "/foreign");
        assert!(out.to_lowercase().contains("skip") || out.to_lowercase().contains("changed"));
    }

    #[cfg(unix)]
    /// Makes a directory read-only and gives it back its write bit when dropped, so the temp dir can be removed even
    /// when an assertion fails first.
    struct ReadOnly(std::path::PathBuf);
    #[cfg(unix)]
    impl ReadOnly {
        fn new(dir: std::path::PathBuf) -> Self {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
            Self(dir)
        }
    }
    #[cfg(unix)]
    impl Drop for ReadOnly {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
        }
    }

    #[cfg(unix)]
    #[test]
    fn zit_failed_removal_stays_recorded_until_a_later_uninstall_removes_it() {
        let f = Fixture::new(); f.dir(".claude");
        assert_eq!(f.install(&["-y"], "").0, 0);
        let manifest_path = f.home(".local/state/ccting/install.json");
        let binary = f.home(&bin(PROGRAM_NAME));
        let read_only = ReadOnly::new(f.home(".local/bin"));
        let (code, _, err) = f.uninstall(&["-y"]);
        assert_eq!(code, 1);
        assert!(err.contains("error: cannot remove"), "{err}");
        let manifest: Value = serde_json::from_str(&read(&manifest_path)).unwrap();
        let recorded = |kind: &str, path: &std::path::Path| {
            manifest["items"].as_array().unwrap().iter().any(|item| item["kind"] == kind && item["path"] == path.to_str().unwrap())
        };
        assert!(recorded("binary", &binary), "binary not recorded: {manifest}");
        assert!(binary.exists());
        let skill = f.home(".claude/skills/ccting/SKILL.md");
        assert!(!recorded("skill", &skill), "removed skill still recorded: {manifest}");
        assert!(!skill.exists());
        assert!(!f.home(".claude.json").exists());
        drop(read_only);
        let (code, out, _) = f.uninstall(&["-y"]);
        assert_eq!(code, 0, "{out}");
        assert!(std::fs::symlink_metadata(&binary).is_err());
        assert!(!manifest_path.exists());
        // The directory install created for the binary stayed recorded while it held the unremoved files.
        assert!(!f.home(".local/bin").exists());
    }

    #[test]
    fn zit_no_manifest_does_not_touch_foreign_files() {
        let f = Fixture::new(); f.write(&bin(PROGRAM_NAME), "foreign");
        let (code, out, _) = f.uninstall(&["-y"]);
        assert_eq!(code, 0); assert!(out.to_lowercase().contains("nothing"));
        assert_eq!(read(f.home(&bin(PROGRAM_NAME))), "foreign");
    }

    #[cfg(unix)]
    #[test]
    fn zit_uninstall_on_a_terminal_asks_nothing_and_removes() {
        let mut f = Fixture::new();
        f.dir(".claude");
        assert_eq!(f.install(&["-y"], "").0, 0);
        assert!(f.home(&bin(PROGRAM_NAME)).exists());
        assert!(f.home(".local/state/ccting/install.json").exists());
        record_link(&f, "recorded-link");
        f.env.interactive = true;
        let (code, out, err) = f.uninstall(&[]);
        assert_eq!(code, 0, "{err}");
        assert!(!out.contains("[y/N]"), "{out}");
        assert!(!out.contains("Nothing removed"), "{out}");
        for path in [bin(PROGRAM_NAME).as_str(), bin("recorded-link").as_str(), ".claude/skills/ccting/SKILL.md", ".local/state/ccting/install.json"] {
            assert!(std::fs::symlink_metadata(f.home(path)).is_err(), "still present: {path}");
        }
    }

    #[test]
    fn zit_uninstall_yes_flags_have_the_same_result_as_no_flag() {
        let mut results = Vec::new();
        for args in [&[][..], &["-y"][..], &["--yes"][..]] {
            let mut f = Fixture::new();
            f.dir(".claude");
            assert_eq!(f.install(&["-y"], "").0, 0);
            f.env.interactive = true;
            let (code, out, err) = f.uninstall(args);
            assert_eq!(code, 0, "{err}");
            assert!(!f.home(&bin(PROGRAM_NAME)).exists());
            assert!(!f.home(".local/state/ccting/install.json").exists());
            let home = f.env.home.to_string_lossy();
            results.push((out.replace(home.as_ref(), "<home>"), err.replace(home.as_ref(), "<home>")));
        }
        assert_eq!(results[0], results[1]);
        assert_eq!(results[0], results[2]);
    }

    // Reproduce a previous install's service using the fake manager only.
    fn legacy_service(f: &Fixture) {
        use super::super::{load_manifest::load_manifest, service::{register_service, service_path, ServiceManager}};
        let mut manifest = load_manifest(&f.state("install.json")).unwrap().unwrap();
        let manager = ServiceManager::for_os(f.env.os).unwrap();
        let path = service_path(manager, &f.env.home, None);
        register_service(manager, &path, &f.home(&bin(PROGRAM_NAME)), &f.state(""), &f.system, &mut manifest, &mut Vec::new()).unwrap();
    }

    #[test]
    fn install_zit_uninstall_removes_service_before_entries() {
        for (os, service) in [
            ("linux", ".config/systemd/user/ccting.service"),
            ("macos", "Library/LaunchAgents/com.codedaptive.ccting.plist"),
        ] {
            let mut f = Fixture::new(); f.env.os = os; f.dir(".claude");
            assert_eq!(f.install(&["-y", "--mode", "mcp"], "").0, 0, "{os}");
            legacy_service(&f);
            assert!(f.home(service).exists(), "{os}: service not installed");
            f.system.calls.borrow_mut().clear();
            let (code, out, err) = f.uninstall(&["-y"]);
            assert_eq!(code, 0, "{os}: {err}");
            let expected: Vec<String> = if os == "linux" {
                vec!["systemctl --user disable --now ccting.service".into(), "systemctl --user daemon-reload".into()]
            } else {
                vec!["id -u".into(), "launchctl bootout gui/501/com.codedaptive.ccting".into()]
            };
            assert_eq!(f.system.lines(), expected, "{os}");
            assert!(!f.home(service).exists(), "{os}");
            assert!(!f.home(".claude.json").exists(), "{os}");
            assert!(!f.state("install.json").exists(), "{os}");
            let service_line = out.lines().position(|line| line.contains(&f.home(service).display().to_string())).unwrap();
            let config_line = out.lines().position(|line| line.contains(&f.home(".claude.json").display().to_string())).unwrap();
            assert!(service_line < config_line, "{os}: {out}");
        }
    }

    #[test]
    fn install_zit_uninstall_preserves_changed_service_without_calls() {
        let f = Fixture::new(); f.dir(".claude");
        assert_eq!(f.install(&["-y", "--mode", "mcp"], "").0, 0);
        legacy_service(&f);
        let service = ".config/systemd/user/ccting.service";
        assert!(f.home(service).exists(), "service not installed");
        f.write(service, "user changed service");
        f.system.calls.borrow_mut().clear();
        let (code, _, err) = f.uninstall(&["-y"]);
        assert_eq!(code, 0, "{err}");
        assert_eq!(read(f.home(service)), "user changed service");
        assert!(f.system.lines().is_empty());
    }

    #[test]
    fn zit_uninstall_help_names_options() {
        let f = Fixture::new();
        let (code, out, _) = f.uninstall(&["--help"]);
        assert_eq!(code, 0);
        assert!(out.contains("-y, --yes"), "{out}");
        assert!(out.contains("never asks"), "{out}");
    }
}
