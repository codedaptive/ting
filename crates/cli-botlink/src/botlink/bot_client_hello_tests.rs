// codechi:test rit
use super::bot_client_hello;
use ::cli_support::ServeEnv;
use ::server_host::daemon::ClientHello;
use std::path::Path;

#[test]
fn the_hello_anchors_at_the_launch_dir_with_no_focus_and_this_processs_allowlist() {
    for (tools, want_tools) in [(Some("node"), "node"), (None, "")] {
        let env = ServeEnv {
            session: Some("team".into()),
            tokens_saved: Some("1".into()),
            tools: tools.map(str::to_string),
            ..ServeEnv::default()
        };
        assert_eq!(
            bot_client_hello(&env, Path::new("/work/repo")),
            ClientHello {
                ccting_client: 1,
                pid: std::process::id(),
                host_pid: None,
                launch_dir: Some("/work/repo".to_string()),
                focus: vec![],
                session: "team".into(),
                tokens_saved: "1".into(),
                tools: want_tools.to_string(),
            },
            "{tools:?}"
        );
    }
}
