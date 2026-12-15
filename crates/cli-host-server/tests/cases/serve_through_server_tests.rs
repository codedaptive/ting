use crate::test_out::SharedOut;
use cli_host_server::serve_through_server;
use ::cli_support_server::ServeEnv;
use ::cli_support_server::ServeMode;
use ::server_core_tools::protocol::ToolRegistry;
use std::io::Cursor;

const IGNORED: &str = "CCTING_NO_DAEMON is ignored: this command answers through the Ting server.\n";

#[test]
fn zut_a_relative_state_dir_is_the_error_and_nothing_is_served() {
    // (CCTING_NO_DAEMON, what is written on errors)
    let rows: [(Option<&str>, &str); 2] = [(None, ""), (Some(""), IGNORED)];
    for (no_daemon, written) in rows {
        let env = ServeEnv {
            mode: ServeMode::Proxy,
            state_dir: Some("relative/state".into()),
            no_daemon: no_daemon.map(String::from),
            ppid_poll: Some("0".into()),
            ..ServeEnv::default()
        };
        let out = SharedOut::default();
        let mut errors = Vec::new();
        let input = Cursor::new("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n");
        let served = serve_through_server(
            &std::env::temp_dir(),
            &[],
            ToolRegistry::new(),
            &env,
            input,
            out.clone(),
            &mut errors,
        );
        let why = served.expect_err("a relative state dir served a session").to_string();
        assert!(why.contains("(it is \"relative/state\")"), "{no_daemon:?}: {why}");
        assert_eq!(String::from_utf8(errors).unwrap(), written, "{no_daemon:?}");
        assert_eq!(out.text(), "", "{no_daemon:?}");
    }
}
