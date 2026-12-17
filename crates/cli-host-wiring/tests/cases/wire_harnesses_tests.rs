mod integration {
    use cli_install_fake::{FakeInstallSystem, test_env};
    use cli_host_harness::{Harness, InstallLocation, InstallMode, InstallOptions};
    use cli_host_manifest::InstallManifest;
    use cli_host_wiring::wire_harnesses;
    use ::ccsrv_daemon::default_state_dir;
    use shared::test_support::TempDir;

    #[test]
    fn zit_only_a_harness_with_headers_picks_a_port_and_registers_the_service() {
        // (os, harnesses, picks a port and registers the service)
        let rows = [
            ("linux", vec![Harness::Grok], false),
            ("windows", vec![Harness::Grok], false),
            ("linux", vec![Harness::Claude, Harness::Grok], true),
        ];
        for (os, targets, serves) in rows {
            let t = TempDir::new("wire-harnesses");
            let home = t.join("home");
            for dir in [".claude", ".grok"] {
                std::fs::create_dir_all(home.join(dir)).unwrap();
            }
            let fake = FakeInstallSystem::new();
            let mut env = test_env(home.clone(), t.join("project"), t.join("exe"));
            env.os = os;
            env.system = Box::new(fake.clone());
            let opts = InstallOptions {
                targets: Some(targets.clone()),
                mode: Some(InstallMode::Mcp),
                location: InstallLocation::Global,
                yes: true,
                no_place: false,
                help: false,
            };
            let ours = t.join("bin/ccting");
            let mut manifest = InstallManifest { path: t.join("manifest/install.json"), items: Vec::new() };
            let mut out = Vec::new();
            let errors = wire_harnesses(&opts, &env, &ours, &mut manifest, &mut &b""[..], &mut out);
            let out = String::from_utf8(out).unwrap();
            assert_eq!(errors, Vec::<String>::new(), "{os} {targets:?}");
            assert!(out.contains("grok is not on PATH"));
            assert!(!home.join(".grok/config.toml").exists());
            let state = default_state_dir(&::server_host_proxy::daemon::TING, None, &home);
            let calls: Vec<String> = if serves {
                vec![
                    format!("pick {}", state.join("http-port").display()),
                    format!("stop {}", state.display()),
                    "systemctl --user daemon-reload".to_owned(),
                    "systemctl --user enable ccting.service".to_owned(),
                    "systemctl --user restart ccting.service".to_owned(),
                ]
            } else {
                Vec::new()
            };
            assert_eq!(fake.lines(), calls, "{os} {targets:?}: calls");
            assert_eq!(state.exists(), serves, "{os} {targets:?}: state dir");
            assert_eq!(home.join(".config/systemd/user/ccting.service").exists(), serves, "{os} {targets:?}: service file");
            assert!(!out.lines().any(|line| line.starts_with("note:")), "{os} {targets:?}: {out}");
        }
    }
}
