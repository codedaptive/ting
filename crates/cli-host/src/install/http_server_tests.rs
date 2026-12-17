// codechi:test rit
mod integration {
    use super::super::{
        fake_install_system::FakeInstallSystem, http_server::http_server, service::ServiceManager, test_support::test_env,
    };
    use ::server_host::daemon::default_state_dir;
    use shared::test_support::TempDir;

    #[test]
    fn zit_linux_gets_its_manager_state_and_port() {
        let t = TempDir::new("http-server");
        let state = default_state_dir(None, &t.join("home"));
        let fake = FakeInstallSystem::new();
        let mut env = test_env(t.join("home"), t.join("project"), t.join("exe"));
        env.system = Box::new(fake.clone());
        let mut out = Vec::new();
        assert_eq!(http_server(&env, &t.join("bin/ccting"), &mut out), Ok(Some((ServiceManager::Systemd, state.clone(), 47123))));
        assert_eq!(fake.lines(), vec![format!("pick {}", state.join("http-port").display())]);
        assert_eq!(String::from_utf8(out).unwrap(), "");
    }
}
