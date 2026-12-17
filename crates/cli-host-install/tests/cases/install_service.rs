use super::*;

#[test]
fn install_zit_install_http_entries_and_login_service() {
    for (os, mode, service, name) in [
        ("linux", "mcp", ".config/systemd/user/ccting.service", "ccting.service"),
        ("macos", "both", "Library/LaunchAgents/com.codedaptive.ccting.plist", "com.codedaptive.ccting"),
    ] {
        let mut f = Fixture::new();
        f.env.os = os;
        f.env.state_dir_var = Some(f.home("server-state").display().to_string());
        for dir in [".claude", ".cursor", ".codex"] { f.dir(dir); }
        let (code, out, err) = f.install(&["-y", "--mode", mode], "");
        assert_eq!(code, 0, "{os}: {err}");
        for (path, entry) in [
            (".claude.json", json!({"type":"http", "url":"http://127.0.0.1:47123/mcp", "headers":{"Ccting-Launch-Dir":"${PWD}", "Ccting-Tools":"${CCTING_MCP_TOOLS:-}", "Ccting-Session":"${CODETEAM_SESSION:-}"}})),
            (".cursor/mcp.json", json!({"command": f.home(".local/bin/ccting").to_str().unwrap(), "args":["serve", "--mcp"]})),
        ] {
            let config: Value = serde_json::from_str(&read(f.home(path))).unwrap();
            assert_eq!(config["mcpServers"][NAME], entry, "{os} {path}");
        }
        let codex = read(f.home(".codex/config.toml"));
        assert!(codex.contains(&format!("[{}.{}]", ENTRY_PATH[0], ENTRY_PATH[1])));
        assert!(codex.lines().any(|line| line == "url = \"http://127.0.0.1:47123/mcp\""));
        assert!(codex.lines().any(|line| line == "env_http_headers = { \"Ccting-Launch-Dir\" = \"PWD\", \"Ccting-Tools\" = \"CCTING_MCP_TOOLS\", \"Ccting-Session\" = \"CODETEAM_SESSION\" }"));
        let service_path = f.home(service);
        assert!(service_path.exists(), "{os}");
        let manifest: Value = serde_json::from_str(&read(f.state("install.json"))).unwrap();
        assert!(manifest["items"].as_array().unwrap().iter().any(|item| item["kind"] == "service" && item["path"] == service_path.to_str().unwrap() && item["command"] == f.home(".local/bin/ccting").to_str().unwrap()), "{os}: {manifest}");
        let mut calls = vec![format!("pick {}", f.home("server-state/http-port").display()), format!("stop {}", f.home("server-state").display())];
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
    assert_eq!(f.system.lines(), vec![format!("pick {}", f.state("http-port").display()), format!("stop {}", default_state_dir(&::server_host_proxy::daemon::TING, None, &f.env.home).display()), "systemctl --user daemon-reload".into(), "systemctl --user enable ccting.service".into(), "systemctl --user restart ccting.service".into()]);
}

#[test]
fn install_zit_install_stop_failure_leaves_http_entry_without_starting_service() {
    let mut f = Fixture::new(); f.dir(".claude");
    let mut fake = FakeInstallSystem::new(); fake.fails.push(format!("stop {}", default_state_dir(&::server_host_proxy::daemon::TING, None, &f.env.home).display()));
    f.env.system = Box::new(fake.clone()); f.system = fake;
    let (code, _, err) = f.install(&["-y", "--mode", "mcp"], "");
    assert_eq!(code, 1, "{err}");
    assert!(err.lines().any(|line| line.starts_with("error: ")), "{err}");
    let config: Value = serde_json::from_str(&read(f.home(".claude.json"))).unwrap();
    assert_eq!(config["mcpServers"][NAME]["url"], "http://127.0.0.1:47123/mcp");
    assert_eq!(f.system.lines(), vec![format!("pick {}", f.state("http-port").display()), format!("stop {}", default_state_dir(&::server_host_proxy::daemon::TING, None, &f.env.home).display())]);
}

#[test]
fn install_zit_install_windows_uses_stdio_without_service() {
    let mut f = Fixture::new(); f.env.os = "windows";
    for dir in [".claude", ".cursor", ".codex"] { f.dir(dir); }
    let (code, out, err) = f.install(&["-y", "--mode", "mcp"], "");
    assert_eq!(code, 0, "{err}");
    for path in [".claude.json", ".cursor/mcp.json"] {
        let config: Value = serde_json::from_str(&read(f.home(path))).unwrap();
        assert_eq!(config["mcpServers"][NAME], json!({"command": f.home(".local/bin/ccting").to_str().unwrap(), "args":["serve", "--mcp"]}), "{path}");
    }
    let codex = read(f.home(".codex/config.toml"));
    assert!(codex.contains(&format!("[{}.{}]", ENTRY_PATH[0], ENTRY_PATH[1])));
    assert!(codex.lines().any(|line| line == format!("command = \"{}\"", f.home(".local/bin/ccting").display())));
    assert!(codex.lines().any(|line| line == "args = [\"serve\", \"--mcp\"]"));
    let manifest: Value = serde_json::from_str(&read(f.state("install.json"))).unwrap();
    assert!(!manifest["items"].as_array().unwrap().iter().any(|item| item["kind"] == "service"));
    assert!(f.system.lines().is_empty());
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
    assert_eq!(f.system.lines(), vec![format!("stop {}", default_state_dir(&::server_host_proxy::daemon::TING, None, &f.env.home).display()), "systemctl --user daemon-reload".into(), "systemctl --user enable ccting.service".into(), "systemctl --user restart ccting.service".into()]);
}
