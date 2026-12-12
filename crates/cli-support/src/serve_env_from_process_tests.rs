use super::{ServeEnv, ServeMode};

fn env(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let vars: Vec<(String, String)> = vars
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    move |name| vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
}

#[test]
fn zut_the_proxy_unless_this_is_the_server() {
    // (CCTING_DAEMON_INTERNAL, CCTING_NO_DAEMON, mode, no_daemon)
    let rows: [(Option<&str>, Option<&str>, ServeMode, Option<&str>); 11] = [
        (None, None, ServeMode::Proxy, None),
        (None, Some(""), ServeMode::Proxy, Some("")),
        (None, Some("0"), ServeMode::Proxy, Some("0")),
        (None, Some("FALSE"), ServeMode::Proxy, Some("FALSE")),
        (None, Some("1"), ServeMode::Proxy, Some("1")),
        (None, Some("yes"), ServeMode::Proxy, Some("yes")),
        (Some("1"), None, ServeMode::Server, None),
        (Some("1"), Some("1"), ServeMode::Server, Some("1")),
        (Some(""), None, ServeMode::Proxy, None),
        (Some("0"), None, ServeMode::Proxy, None),
        (Some("FALSE"), None, ServeMode::Proxy, None),
    ];
    for (internal, no_daemon, mode, kept) in rows {
        let mut vars = Vec::new();
        vars.extend(internal.map(|v| ("CCTING_DAEMON_INTERNAL", v)));
        vars.extend(no_daemon.map(|v| ("CCTING_NO_DAEMON", v)));
        let got = ServeEnv::from_process(&env(&vars), 5);
        assert_eq!(got.mode, mode, "{internal:?} {no_daemon:?}");
        assert_eq!(got.no_daemon.as_deref(), kept, "{internal:?} {no_daemon:?}");
    }
}

#[test]
fn zut_login_service_is_independent_of_daemon_internal() {
    for (vars, expected) in [
        (&[][..], false),
        (&[("CCTING_LOGIN_SERVICE", "1")], true),
        (&[("CCTING_LOGIN_SERVICE", "0")], false),
        (&[("CCTING_LOGIN_SERVICE", "false")], false),
        (&[("CCTING_LOGIN_SERVICE", "FALSE")], false),
        (&[("CCTING_LOGIN_SERVICE", "")], false),
        (&[("CCTING_DAEMON_INTERNAL", "1")], false),
    ] {
        assert_eq!(
            ServeEnv::from_process(&env(vars), 42).login_service,
            expected,
            "{vars:?}"
        );
    }
}

#[test]
fn zut_reads_each_variable_and_keeps_the_parent_pid() {
    let e = env(&[
        ("CCTING_NO_DAEMON", "1"),
        ("CODETEAM_SESSION", "team"),
        ("CCTING_TOKENS_SAVED", "0"),
        ("CCTING_MCP_TOOLS", "node"),
        ("CCTING_PROJECT_IDLE_TIMEOUT_MS", "100"),
        ("CCTING_STATE_DIR", "/s"),
        ("XDG_STATE_HOME", "/xdg"),
        ("CCTING_HOST_PPID", "9"),
        ("CCTING_PPID_POLL_MS", "0"),
        ("CCTING_DAEMON_CLIENT_SWEEP_MS", "1"),
        ("CCTING_DAEMON_INSTALL_CHECK_MS", "250"),
        ("CCTING_STARTUP_HANDSHAKE_TIMEOUT_MS", "2"),
        ("CCTING_NO_WATCHDOG", "yes"),
        ("CCTING_WATCHDOG_TIMEOUT_MS", "3"),
        ("CCTING_DAEMON_RETRY_MS", "4"),
        ("CCTING_DAEMON_RETRY_MAX_MS", "5"),
    ]);
    let got = ServeEnv::from_process(&e, 77);
    assert_eq!(got.no_daemon.as_deref(), Some("1"));
    assert_eq!(got.session.as_deref(), Some("team"));
    assert_eq!(got.tokens_saved.as_deref(), Some("0"));
    assert_eq!(got.tools.as_deref(), Some("node"));
    assert_eq!(got.project_idle.as_deref(), Some("100"));
    assert_eq!(got.state_dir.as_deref(), Some("/s"));
    assert_eq!(got.xdg_state_home.as_deref(), Some("/xdg"));
    assert_eq!(got.host_ppid.as_deref(), Some("9"));
    assert_eq!(got.ppid_poll.as_deref(), Some("0"));
    assert_eq!(got.client_sweep.as_deref(), Some("1"));
    assert_eq!(got.install_check.as_deref(), Some("250"));
    assert_eq!(got.startup_handshake.as_deref(), Some("2"));
    assert_eq!(got.no_watchdog.as_deref(), Some("yes"));
    assert_eq!(got.watchdog_timeout.as_deref(), Some("3"));
    assert_eq!(got.daemon_retry.as_deref(), Some("4"));
    assert_eq!(got.daemon_retry_max.as_deref(), Some("5"));
    assert_eq!(got.parent_pid, 77);
}

#[test]
fn zut_xdg_state_home_preserves_absent_and_empty_values() {
    assert_eq!(ServeEnv::from_process(&env(&[]), 5).xdg_state_home, None);
    assert_eq!(ServeEnv::from_process(&env(&[("XDG_STATE_HOME", "")]), 5).xdg_state_home.as_deref(), Some(""));
}

#[cfg(windows)]
mod integration {
    use super::ServeEnv;
    use ::shared::test_support::TempDir;
    use std::path::PathBuf;

    #[test]
    fn zit_windows_without_home_finds_the_state_dir_under_userprofile() {
        let tmp = TempDir::new("serve-userprofile");
        let profile = tmp.join("profile");
        std::fs::create_dir(&profile).unwrap();
        let expected = std::fs::canonicalize(&profile).unwrap().join(".local/state/ccting");
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "serve_env_from_process_tests::integration::zit_userprofile_child",
                "--nocapture",
            ])
            .env_remove("HOME")
            .env_remove("CCTING_STATE_DIR")
            .env_remove("XDG_STATE_HOME")
            .env("USERPROFILE", profile)
            .env("CCTING_TEST_EXPECT_STATE", expected)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed;"));
    }

    #[test]
    fn zit_userprofile_child() {
        let Some(expected) = std::env::var_os("CCTING_TEST_EXPECT_STATE") else {
            return;
        };
        assert_eq!(
            ServeEnv::from_process(&|n| std::env::var(n).ok(), 0).state_dir_for_serve(&mut Vec::new()),
            Ok(PathBuf::from(expected))
        );
    }
}
