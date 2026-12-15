use shared::test_support::TempDir;

#[test]
fn idle_installation_services() {
    let temp = TempDir::new("process-install-system");
    cli_install_api::contract(&cli_host_server::ProcessInstallSystem, &temp.path);
}

#[test]
fn spawn_and_stderr_failures_name_the_command() {
    use cli_install_api::InstallSystem;
    let process = cli_host_server::ProcessInstallSystem;
    let missing = process.run("/missing/command", &["arg"]).unwrap_err();
    assert!(missing.starts_with("/missing/command arg: "));
    let stderr = process.run("sh", &["-c", "echo wrong >&2 && exit 1"]).unwrap_err();
    assert_eq!(stderr, "sh -c echo wrong >&2 && exit 1: wrong");
}
