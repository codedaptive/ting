// codechi:test rit
mod integration {
    use super::super::{fake_install_system::FakeInstallSystem, http_port::http_port, test_support::test_env};
    use shared::test_support::TempDir;

    #[test]
    fn zit_uses_the_recorded_port_else_picks_one() {
        let t = TempDir::new("http-port");
        let state = t.join("state");
        let rows: [(Option<&str>, u16, Vec<String>); 2] = [
            (Some("5123\n"), 5123, Vec::new()),
            (None, 47123, vec![format!("pick {}", state.join("http-port").display())]),
        ];
        for (recorded, expected, calls) in rows {
            let _ = std::fs::remove_dir_all(&state);
            if let Some(text) = recorded {
                std::fs::create_dir_all(&state).unwrap();
                std::fs::write(state.join("http-port"), text).unwrap();
            }
            let fake = FakeInstallSystem::new();
            let mut env = test_env(t.join("home"), t.join("home"), t.join("exe"));
            env.system = Box::new(fake.clone());
            assert_eq!(http_port(&env, &state), Ok(expected), "{recorded:?}");
            assert_eq!(fake.lines(), calls, "{recorded:?}");
        }
    }
}
