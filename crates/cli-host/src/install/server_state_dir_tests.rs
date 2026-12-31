// codechi:test rit
mod integration {
    use super::super::{server_state_dir::server_state_dir, test_support::test_env};
    use ::server_host::daemon::default_state_dir;
    use shared::test_support::TempDir;
    use std::path::PathBuf;

    #[test]
    fn zit_resolves_the_state_dir_as_the_server_does() {
        let t = TempDir::new("server-state-dir");
        let xdg = t.join("xdg").display().to_string();
        let ccting = t.join("ccting").display().to_string();
        let home = t.join("home");
        let rows: [(Option<&str>, Option<&str>, Result<PathBuf, ()>); 4] = [
            (None, None, Ok(default_state_dir(None, &home))),
            (None, Some(&xdg), Ok(default_state_dir(Some(&xdg), &home))),
            (Some(&ccting), Some(&xdg), Ok(t.join("ccting"))),
            (Some("relative/state"), None, Err(())),
        ];
        for (state_dir_var, xdg_state_home, expected) in rows {
            let mut env = test_env(home.clone(), home.clone(), t.join("exe"));
            env.state_dir_var = state_dir_var.map(str::to_owned);
            env.xdg_state_home = xdg_state_home.map(str::to_owned);
            let got = server_state_dir(&env).map_err(|_| ());
            assert_eq!(got, expected, "{state_dir_var:?} {xdg_state_home:?}");
        }
    }
}
