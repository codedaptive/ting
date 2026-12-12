// codechi:test rit
mod integration {
    use super::super::{fake_install_system::FakeInstallSystem, harness::Harness, install_location::InstallLocation, json_mcp_entry::NAME, test_support::{read, Fixture}, toml_mcp_entry::ENTRY_PATH};
    use ::server_host::daemon::default_state_dir;
    use serde_json::{json, Value};
    use shared::PROGRAM_NAME;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    fn bin(name: &str) -> String { format!(".local/bin/{name}") }

    #[cfg(unix)]
    #[test]
    fn zit_places_executable_without_links_and_manifest() {
        let f = Fixture::new();
        assert_eq!(f.install(&["-y"], "").0, 0);
        let binary = f.home(&bin(PROGRAM_NAME));
        assert_eq!(std::fs::read(&binary).unwrap(), b"ccting executable bytes");
        assert_ne!(std::fs::metadata(&binary).unwrap().permissions().mode() & 0o111, 0);
        let placed: Vec<_> = std::fs::read_dir(f.home(".local/bin")).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(placed, [PROGRAM_NAME], "one name, no link");
        let manifest: Value = serde_json::from_str(&read(f.home(".local/state/ccting/install.json"))).unwrap();
        let items = manifest["items"].as_array().unwrap();
        assert!(items.iter().any(|item| item["kind"] == "binary" && item["path"] == binary.to_str().unwrap()), "no binary item: {manifest}");
        assert!(!items.iter().any(|item| item["kind"] == "link"), "a link item: {manifest}");
    }

    #[cfg(unix)]
    #[test]
    fn zit_install_retires_a_recorded_link_and_leaves_a_changed_one() {
        let f = Fixture::new();
        let (binary, link, changed) = (f.home(&bin(PROGRAM_NAME)), f.home(&bin("retired")), f.home(&bin("changed")));
        f.dir(".local/bin");
        std::os::unix::fs::symlink(&binary, &link).unwrap();
        std::os::unix::fs::symlink(f.home("elsewhere"), &changed).unwrap();
        let items = [&link, &changed].map(|path| json!({"kind": "link", "path": path, "target": binary}));
        f.write(".local/state/ccting/install.json", &json!({"items": items}).to_string());
        assert_eq!(f.install(&["-y"], "").0, 0);
        assert!(std::fs::symlink_metadata(&link).is_err(), "the recorded link is still there");
        assert_eq!(std::fs::read_link(&changed).unwrap(), f.home("elsewhere"));
        let manifest: Value = serde_json::from_str(&read(f.home(".local/state/ccting/install.json"))).unwrap();
        let links: Vec<&Value> = manifest["items"].as_array().unwrap().iter().filter(|item| item["kind"] == "link").map(|item| &item["path"]).collect();
        assert_eq!(links, [changed.to_str().unwrap()], "{manifest}");
    }

    #[cfg(unix)]
    #[test]
    fn zit_dangling_json_config_reports_error() {
        let f = Fixture::new();
        f.dir(".claude");
        let path = f.home(".claude.json");
        let target = f.home("missing-config");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let (code, _, err) = f.install(&["-y", "--target", "claude", "--mode", "mcp"], "");
        assert_eq!(code, 1, "{err}");
        assert!(!err.is_empty());
        assert_eq!(std::fs::read_link(&path).unwrap(), target);
        assert!(!target.exists());
    }

    #[test]
    fn zit_no_place_and_package_prefixes_skip_binary_copy() {
        for (prefix, args, message) in [(None, vec!["-y", "--no-place"], "skip"), (Some("/opt/homebrew"), vec!["-y"], "/opt/homebrew"), (Some("/usr/local"), vec!["-y"], "/usr/local"), (Some("/home/linuxbrew/.linuxbrew"), vec!["-y"], "/home/linuxbrew/.linuxbrew")] {
            let mut f = Fixture::new();
            if let Some(prefix) = prefix { f.env.current_exe = format!("{prefix}/bin/{PROGRAM_NAME}").into(); }
            let (code, out, _) = f.install(&args, "");
            assert_eq!(code, 0);
            assert!(out.to_lowercase().contains(message));
            assert!(!f.home(".local/bin").exists());
        }
    }

    #[test]
    fn zit_existing_unowned_binary_is_preserved() {
        let f = Fixture::new();
        f.write(&bin(PROGRAM_NAME), "foreign binary");
        let (code, out, _) = f.install(&["-y"], "");
        assert_eq!(code, 0);
        assert_eq!(read(f.home(&bin(PROGRAM_NAME))), "foreign binary");
        assert!(out.to_lowercase().contains("skip"));
    }

    #[test]
    fn zit_path_note_only_when_bin_is_not_on_path() {
        for on_path in [false, true] {
            let mut f = Fixture::new();
            if on_path { f.env.path = Some(f.home(".local/bin").display().to_string()); }
            let (code, out, _) = f.install(&["-y"], "");
            assert_eq!(code, 0);
            let note = out.lines().any(|line| line.contains("PATH") && line.contains(&f.home(".local/bin").display().to_string()));
            assert_eq!(note, !on_path);
        }
    }

    #[test]
    fn zit_no_terminal_without_yes_places_binary_and_wires_nothing() {
        let f = Fixture::new();
        f.dir(".claude");
        f.dir(".codex");
        let (code, out, err) = f.install(&[], "");
        assert_eq!(code, 0, "{err}");
        assert!(f.home(".local/bin/ccting").is_file());
        for path in [".claude/skills/ccting/SKILL.md", ".agents/skills/ccting/SKILL.md", ".claude.json", ".codex/config.toml"] {
            assert!(!f.home(path).exists(), "unexpected {path}");
        }
        assert!(f.system.lines().is_empty());
        assert!(out.contains("detected: claude, codex"));
        assert!(out.lines().any(|line| line == "run with -y to wire them"));
    }

    #[test]
    fn install_zit_detected_harnesses_default_to_both_and_preserve_json() {
        let f = Fixture::new();
        f.dir(".claude"); f.dir(".codex"); f.dir(".grok"); f.dir(".cursor");
        f.write(".claude.json", "{\"first\":1,\"last\":2}");
        assert_eq!(f.install(&["-y"], "").0, 0);
        let skill = read(f.home(".claude/skills/ccting/SKILL.md"));
        assert!(skill.contains("name: ccting") && skill.contains("explore"));
        assert!(f.home(".agents/skills/ccting/SKILL.md").exists());
        assert!(f.home(".grok/skills/ccting/SKILL.md").exists());
        assert!(!f.home(".cursor/skills").exists());
        assert!(!f.home(".cursor/mcp.json").exists());
        let raw = read(f.home(".claude.json"));
        assert!(raw.find("first").unwrap() < raw.find("last").unwrap());
        let config: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(config["first"], 1); assert_eq!(config["last"], 2);
        assert_eq!(config["mcpServers"][NAME], json!({"type":"http", "url":"http://127.0.0.1:47123/mcp", "headers":{"Ccting-Launch-Dir":"${PWD}", "Ccting-Tools":"${CCTING_MCP_TOOLS:-}", "Ccting-Session":"${CODETEAM_SESSION:-}"}}));
        let codex = read(f.home(".codex/config.toml"));
        assert!(codex.contains(&format!("[{}.{}]", ENTRY_PATH[0], ENTRY_PATH[1])));
        assert!(codex.lines().any(|line| line == "url = \"http://127.0.0.1:47123/mcp\""));
        assert!(codex.lines().any(|line| line == "env_http_headers = { \"Ccting-Launch-Dir\" = \"PWD\", \"Ccting-Tools\" = \"CCTING_MCP_TOOLS\", \"Ccting-Session\" = \"CODETEAM_SESSION\" }"));
    }

    #[test]
    fn zit_grok_and_target_modes() {
        for mode in ["skill", "mcp"] {
            let mut f = Fixture::new(); f.dir(".claude"); f.dir(".codex"); f.dir(".grok");
            let grok = f.grok("[]");
            assert_eq!(f.install(&["-y", "--target", "grok", "--mode", mode], "").0, 0);
            assert_eq!(f.home(".grok/skills/ccting/SKILL.md").exists(), mode == "skill");
            let calls = if mode == "mcp" {
                vec![format!("{grok} mcp list --json"), format!("{grok} mcp add --scope user ccting -- {} serve --mcp", f.home(".local/bin/ccting").display())]
            } else { Vec::new() };
            assert_eq!(f.system.lines(), calls);
            assert!(!f.home(".grok/config.toml").exists());
            assert!(!f.home(".cursor").exists());
            assert!(!f.home(".claude.json").exists());
            assert!(!f.home(".agents/skills/ccting/SKILL.md").exists());
        }
        let f = Fixture::new(); f.dir(".claude"); f.dir(".codex");
        assert_eq!(f.install(&["-y", "--target", "codex"], "").0, 0);
        assert!(f.home(".agents/skills/ccting/SKILL.md").exists());
        assert!(!f.home(".claude/skills/ccting/SKILL.md").exists());
        let f = Fixture::new();
        let (code, out, _) = f.install(&["-y", "--target", "grok"], "");
        assert_eq!(code, 0); assert!(out.to_lowercase().contains("skip"));
        let (code, _, err) = f.install(&["-y", "--target", "cursor"], "");
        assert_eq!(code, 1);
        assert!(err.contains("cursor is no longer offered; Grok Build is 'grok'"));
        let (code, _, err) = f.install(&["-y", "--target", "bogus"], "");
        assert_eq!(code, 1); assert!(err.contains("error: unknown harness 'bogus' (known: claude, codex, grok)"));
    }

    #[test]
    fn install_zit_local_claude_config_uses_project_not_home() {
        let f = Fixture::new(); f.dir(".claude");
        assert_eq!(f.install(&["-y", "--target", "claude", "--location", "local"], "").0, 0);
        assert!(f.env.cwd.join(".claude/skills/ccting/SKILL.md").exists());
        let config: Value = serde_json::from_str(&read(f.env.cwd.join(".mcp.json"))).unwrap();
        assert_eq!(config["mcpServers"][NAME], json!({"type":"http", "url":"http://127.0.0.1:47123/mcp", "headers":{"Ccting-Launch-Dir":"${PWD}", "Ccting-Tools":"${CCTING_MCP_TOOLS:-}", "Ccting-Session":"${CODETEAM_SESSION:-}"}}));
        assert!(!f.home(".claude.json").exists());
    }

    #[test]
    fn zit_foreign_entries_and_skills_are_never_replaced() {
        let f = Fixture::new(); f.dir(".claude"); f.dir(".codex");
        let claude = "{\"mcpServers\":{\"ccting\":{\"command\":\"/opt/homebrew/bin/ccting\",\"args\":[\"serve\",\"--mcp\"]}}}";
        let codex = "[mcp_servers.ccting]\ncommand = \"/foreign\"\nargs = [\"serve\", \"--mcp\"]\n";
        f.write(".claude.json", claude); f.write(".codex/config.toml", codex);
        let (code, out, _) = f.install(&["-y"], "");
        assert_eq!(code, 0); assert!(out.to_lowercase().contains("skip"));
        assert_eq!(serde_json::from_str::<Value>(&read(f.home(".claude.json"))).unwrap(), serde_json::from_str::<Value>(claude).unwrap());
        assert_eq!(read(f.home(".codex/config.toml")), codex);
        assert!(f.home(".claude/skills/ccting/SKILL.md").exists());
        let f = Fixture::new(); f.dir(".claude"); f.write(".claude/skills/ccting/SKILL.md", "foreign skill");
        let (code, out, _) = f.install(&["-y"], "");
        assert_eq!(code, 0); assert!(out.to_lowercase().contains("skip"));
        assert_eq!(read(f.home(".claude/skills/ccting/SKILL.md")), "foreign skill");
    }

    #[test]
    fn zit_reinstall_is_idempotent_and_replaces_owned_binary() {
        let f = Fixture::new(); f.dir(".claude"); f.dir(".codex");
        assert_eq!(f.install(&["-y"], "").0, 0);
        let manifest = read(f.home(".local/state/ccting/install.json"));
        std::fs::write(&f.env.current_exe, b"new version").unwrap();
        assert_eq!(f.install(&["-y"], "").0, 0);
        assert_eq!(std::fs::read(f.home(&bin(PROGRAM_NAME))).unwrap(), b"new version");
        assert_eq!(read(f.home(".claude.json")).matches("\"ccting\"").count(), 1);
        assert_eq!(read(f.home(".codex/config.toml")).matches("[mcp_servers.ccting]").count(), 1);
        let mut before: Value = serde_json::from_str(&manifest).unwrap();
        let mut after: Value = serde_json::from_str(&read(f.home(".local/state/ccting/install.json"))).unwrap();
        let binary_digest = |value: &mut Value| {
            value["items"].as_array_mut().unwrap().iter_mut().find(|item| item["kind"] == "binary").unwrap().as_object_mut().unwrap().remove("digest").unwrap()
        };
        assert_ne!(binary_digest(&mut before), binary_digest(&mut after));
        assert_eq!(after, before);
    }

    #[test]
    fn zit_absolute_xdg_state_home_hosts_manifest() {
        let mut f = Fixture::new();
        f.env.xdg_state_home = Some(f.temp.join("xdg").display().to_string());
        assert_eq!(f.install(&["-y"], "").0, 0);
        assert!(f.temp.join("xdg/ccting/install.json").exists());
        assert!(!f.home(".local/state/ccting/install.json").exists());
    }

    #[test]
    fn zit_interactive_picker_confirms_detected_both() {
        let mut f = Fixture::new(); f.dir(".claude"); f.dir(".codex"); f.env.interactive = true;
        assert_eq!(f.install(&[], "y\ny\n\n").0, 0);
        assert!(f.home(".claude/skills/ccting/SKILL.md").exists());
        assert!(f.home(".agents/skills/ccting/SKILL.md").exists());
        assert!(f.home(".claude.json").exists());
        assert!(f.home(".codex/config.toml").exists());
    }

    #[test]
    fn install_zit_install_http_entries_and_login_service() {
        for (os, mode, service, name) in [
            ("linux", "mcp", ".config/systemd/user/ccting.service", "ccting.service"),
            ("macos", "both", "Library/LaunchAgents/com.codedaptive.ccting.plist", "com.codedaptive.ccting"),
        ] {
            let mut f = Fixture::new();
            f.env.os = os;
            f.env.state_dir_var = Some(f.home("server-state").display().to_string());
            for dir in [".claude", ".grok", ".codex"] { f.dir(dir); }
            let grok = f.grok("[]");
            let (code, out, err) = f.install(&["-y", "--mode", mode], "");
            assert_eq!(code, 0, "{os}: {err}");
            let config: Value = serde_json::from_str(&read(f.home(".claude.json"))).unwrap();
            assert_eq!(config["mcpServers"][NAME], json!({"type":"http", "url":"http://127.0.0.1:47123/mcp", "headers":{"Ccting-Launch-Dir":"${PWD}", "Ccting-Tools":"${CCTING_MCP_TOOLS:-}", "Ccting-Session":"${CODETEAM_SESSION:-}"}}), "{os}");
            let codex = read(f.home(".codex/config.toml"));
            assert!(codex.contains(&format!("[{}.{}]", ENTRY_PATH[0], ENTRY_PATH[1])));
            assert!(codex.lines().any(|line| line == "url = \"http://127.0.0.1:47123/mcp\""));
            assert!(codex.lines().any(|line| line == "env_http_headers = { \"Ccting-Launch-Dir\" = \"PWD\", \"Ccting-Tools\" = \"CCTING_MCP_TOOLS\", \"Ccting-Session\" = \"CODETEAM_SESSION\" }"));
            let service_path = f.home(service);
            assert!(service_path.exists(), "{os}");
            let manifest: Value = serde_json::from_str(&read(f.state("install.json"))).unwrap();
            assert!(manifest["items"].as_array().unwrap().iter().any(|item| item["kind"] == "service" && item["path"] == service_path.to_str().unwrap() && item["command"] == f.home(".local/bin/ccting").to_str().unwrap()), "{os}: {manifest}");
            let mut calls = vec![format!("pick {}", f.home("server-state/http-port").display()),
                format!("{grok} mcp list --json"),
                format!("{grok} mcp add --scope user ccting -- {} serve --mcp", f.home(".local/bin/ccting").display()),
                format!("stop {}", f.home("server-state").display())];
            if os == "linux" {
                calls.extend(["systemctl --user daemon-reload".into(), "systemctl --user enable ccting.service".into(), "systemctl --user restart ccting.service".into()]);
            } else {
                calls.extend(["id -u".into(), "launchctl bootout gui/501/com.codedaptive.ccting".into(), "launchctl enable gui/501/com.codedaptive.ccting".into(), format!("launchctl bootstrap gui/501 {}", service_path.display())]);
            }
            assert_eq!(f.system.lines(), calls, "{os}");
            assert!(out.contains(name) && out.contains("ccting daemon"), "{os}: {out}");
        }
    }

    #[test]
    fn install_zit_install_stops_answering_server_before_start() {
        let mut f = Fixture::new(); f.dir(".claude");
        let mut fake = FakeInstallSystem::new(); fake.running = Some(4242);
        f.env.system = Box::new(fake.clone()); f.system = fake;
        let (code, out, err) = f.install(&["-y", "--mode", "mcp"], "");
        assert_eq!(code, 0, "{err}");
        assert!(out.contains("4242"), "{out}");
        assert_eq!(f.system.lines(), vec![format!("pick {}", f.state("http-port").display()), format!("stop {}", default_state_dir(None, &f.env.home).display()), "systemctl --user daemon-reload".into(), "systemctl --user enable ccting.service".into(), "systemctl --user restart ccting.service".into()]);
    }

    #[test]
    fn install_zit_install_stop_failure_leaves_http_entry_without_starting_service() {
        let mut f = Fixture::new(); f.dir(".claude");
        let mut fake = FakeInstallSystem::new(); fake.fails.push(format!("stop {}", default_state_dir(None, &f.env.home).display()));
        f.env.system = Box::new(fake.clone()); f.system = fake;
        let (code, _, err) = f.install(&["-y", "--mode", "mcp"], "");
        assert_eq!(code, 1, "{err}");
        assert!(err.lines().any(|line| line.starts_with("error: ")), "{err}");
        let config: Value = serde_json::from_str(&read(f.home(".claude.json"))).unwrap();
        assert_eq!(config["mcpServers"][NAME]["url"], "http://127.0.0.1:47123/mcp");
        assert_eq!(f.system.lines(), vec![format!("pick {}", f.state("http-port").display()), format!("stop {}", default_state_dir(None, &f.env.home).display())]);
    }

    #[test]
    fn install_zit_install_windows_uses_stdio_without_service() {
        let mut f = Fixture::new(); f.env.os = "windows";
        let grok = f.grok("[]");
        for dir in [".claude", ".grok", ".codex"] { f.dir(dir); }
        let (code, out, err) = f.install(&["-y", "--mode", "mcp"], "");
        assert_eq!(code, 0, "{err}");
        {
            let path = ".claude.json";
            let config: Value = serde_json::from_str(&read(f.home(path))).unwrap();
            assert_eq!(config["mcpServers"][NAME], json!({"command": f.home(".local/bin/ccting").to_str().unwrap(), "args":["serve", "--mcp"]}), "{path}");
        }
        let codex = read(f.home(".codex/config.toml"));
        assert!(codex.contains(&format!("[{}.{}]", ENTRY_PATH[0], ENTRY_PATH[1])));
        assert!(codex.lines().any(|line| line == format!("command = \"{}\"", f.home(".local/bin/ccting").display())));
        assert!(codex.lines().any(|line| line == "args = [\"serve\", \"--mcp\"]"));
        let manifest: Value = serde_json::from_str(&read(f.state("install.json"))).unwrap();
        assert!(!manifest["items"].as_array().unwrap().iter().any(|item| item["kind"] == "service"));
        assert_eq!(f.system.lines(), [format!("{grok} mcp list --json"),
            format!("{grok} mcp add --scope user ccting -- {} serve --mcp", f.home(".local/bin/ccting").display())]);
        assert!(!f.home(".config/systemd/user/ccting.service").exists());
        assert!(!f.home("Library/LaunchAgents/com.codedaptive.ccting.plist").exists());
        assert!(out.lines().any(|line| line.contains("service") && line.contains("serve --mcp")), "{out}");
    }

    #[test]
    fn install_zit_install_skill_has_no_port_or_service() {
        let f = Fixture::new(); f.dir(".claude");
        assert_eq!(f.install(&["-y", "--mode", "skill"], "").0, 0);
        assert!(Harness::Claude.skill_path(&f.env.home, &f.env.cwd, InstallLocation::Global).exists());
        assert!(!f.state("http-port").exists());
        assert!(!f.home(".config/systemd/user/ccting.service").exists());
        assert!(f.system.lines().is_empty());
    }

    #[test]
    fn install_zit_install_uses_recorded_http_port() {
        let f = Fixture::new(); f.dir(".claude");
        f.write(f.state("http-port").to_str().unwrap(), "5123\n");
        let (code, _, err) = f.install(&["-y", "--mode", "mcp"], "");
        assert_eq!(code, 0, "{err}");
        let config: Value = serde_json::from_str(&read(f.home(".claude.json"))).unwrap();
        assert_eq!(config["mcpServers"][NAME]["url"], "http://127.0.0.1:5123/mcp");
        assert_eq!(f.system.lines(), vec![format!("stop {}", default_state_dir(None, &f.env.home).display()), "systemctl --user daemon-reload".into(), "systemctl --user enable ccting.service".into(), "systemctl --user restart ccting.service".into()]);
    }

    #[test]
    fn zit_install_help_names_options() {
        let f = Fixture::new();
        let (code, out, _) = f.install(&["--help"], "");
        assert_eq!(code, 0);
        for text in ["install", "--target", "--mode", "--location", "--no-place"] { assert!(out.contains(text), "missing {text}"); }
        assert!(!out.contains("--short-name"), "{out}");
    }
}
