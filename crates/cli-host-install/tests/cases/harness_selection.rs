use super::*;

#[test]
fn install_zit_detected_harnesses_default_to_both_and_preserve_json() {
    let f = Fixture::new();
    f.dir(".claude"); f.dir(".codex");
    f.write(".claude.json", "{\"first\":1,\"last\":2}");
    assert_eq!(f.install(&["-y"], "").0, 0);
    let skill = read(f.home(".claude/skills/ccting/SKILL.md"));
    assert!(skill.contains("name: ccting") && skill.contains("explore"));
    assert!(f.home(".agents/skills/ccting/SKILL.md").exists());
    assert!(!f.home(".cursor").exists());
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
        let f = Fixture::new(); f.dir(".claude"); f.dir(".codex"); f.dir(".grok"); f.dir(".cursor");
        assert_eq!(f.install(&["-y", "--target", "grok", "--mode", mode], "").0, 0);
        assert_eq!(f.home(".grok/skills/ccting/SKILL.md").exists(), mode == "skill");
        assert!(!f.home(".cursor/mcp.json").exists());
        assert!(!f.home(".grok/config.toml").exists());
        assert!(f.system.lines().is_empty());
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
    assert_eq!(f.install(&["--target", "cursor"], "").0, 1);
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
    assert_eq!(f.install(&[], "\n\n").0, 0);
    assert!(f.home(".claude/skills/ccting/SKILL.md").exists());
    assert!(f.home(".agents/skills/ccting/SKILL.md").exists());
    assert!(f.home(".claude.json").exists());
    assert!(f.home(".codex/config.toml").exists());
}
