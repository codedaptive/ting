use cli_install_fake::FakeInstallSystem;

#[test]
fn installation_help_selects_the_requested_command_without_side_effects() {
    for command in ["install", "uninstall"] {
        let system = FakeInstallSystem::new();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = cli_routes::run_install(Box::new(system.clone()), command, &["--help".into()], &mut out, &mut err);
        assert_eq!(code, 0);
        assert!(String::from_utf8(out).unwrap().contains(&format!(" {command} [options]\n")));
        assert!(system.lines().is_empty() && err.is_empty());
    }
}
