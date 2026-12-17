use cli_install_api::InstallSystem;
use cli_install_fake::{test_env, FakeInstallSystem};
use std::path::Path;

#[test]
fn idle_installation_services() {
    let fake = FakeInstallSystem::new();
    cli_install_api::contract(&fake, Path::new("/state"));
    assert_eq!(fake.lines(), ["pick /state/port", "pick /state/port", "stop /state", "echo one two", "false"]);
}

#[test]
fn environments_share_only_injected_state() {
    let env = test_env("/home".into(), "/project".into(), "/bin/tool".into());
    assert_eq!(env.os, "linux");
    assert!(!env.interactive);
    assert_eq!(env.system.run("id", &["-u"]).unwrap(), "501\n");
    let mut fake = FakeInstallSystem::new();
    let first = fake.clone();
    fake.port = 50001;
    assert_eq!(first.pick_http_port(Path::new("a")).unwrap(), 47123);
    assert_eq!(fake.pick_http_port(Path::new("a")).unwrap(), 47123);
    assert_eq!(fake.pick_http_port(Path::new("b")).unwrap(), 50001);
    fake.running = Some(42);
    assert_eq!(fake.stop_server(Path::new("a")), Ok(Some(42)));
    fake.fails = vec!["stop a".into(), "command arg".into()];
    assert!(fake.stop_server(Path::new("a")).is_err());
    assert!(fake.run("command", &["arg"]).is_err());
    assert_eq!(fake.lines(), first.lines());
}

#[test]
fn grok_updates_only_the_named_server() {
    let system = FakeInstallSystem::new();
    for name in ["other", "ccting"] {
        system.run("grok", &["mcp", "add", name, "--", "/bin/old"]).unwrap();
    }
    let clone = system.clone();
    clone.run("grok", &["mcp", "add", "ccting", "--", "/new", "serve", "--mcp"]).unwrap();
    assert_eq!(system.run("grok", &["mcp", "list"]).unwrap(), "ccting: /new serve --mcp\nother: /bin/old\n");
    system.run("grok", &["mcp", "remove", "ccting"]).unwrap();
    assert_eq!(clone.run("grok", &["mcp", "list"]).unwrap(), "other: /bin/old\n");
    assert!(clone.run("grok", &["mcp", "add"]).is_err());
}
