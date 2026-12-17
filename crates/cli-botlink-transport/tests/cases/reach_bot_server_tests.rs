use crate::test_daemon::start;
use cli_botlink_transport::{bot_client_hello, reach_bot_server};
use ::cli_support_server::ServeEnv;
use ::shared::test_support::TempDir;

const VERSION: &str = env!("CARGO_PKG_VERSION");

mod integration {
    use super::*;

    // Every case has a server of this or a newer version answering, or fails before the search: a start would run
    // `current_exe()`, which here is the test harness.
    #[test]
    fn zit_the_state_dirs_server_is_reached_or_the_reason_is_the_error() {
        let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let tmp = TempDir::new("bot-reach");
        let in_state = |dir: &std::path::Path| ServeEnv {
            state_dir: Some(dir.display().to_string()),
            ..ServeEnv::default()
        };

        let ours = tmp.path.join("ours");
        let daemon = start(&ours, VERSION);
        let env = in_state(&ours);
        let stream = reach_bot_server(&env, &bot_client_hello(&env, &tmp.path)).unwrap();
        // A named pipe has no peer address to compare, so the socket it reached is checked on unix only.
        #[cfg(unix)]
        {
            let peer = stream.peer_addr().unwrap();
            assert_eq!(peer.as_pathname(), Some(daemon.socket_path.as_path()));
        }
        drop(stream);
        daemon.stop();

        let newer = tmp.path.join("newer");
        let daemon = start(&newer, "999999.0.0");
        let env = in_state(&newer);
        let err = reach_bot_server(&env, &bot_client_hello(&env, &tmp.path)).unwrap_err();
        assert_eq!(
            err,
            format!(
                "cannot reach or start the Ting server: a server of version 999999.0.0 answers on {}, and this \
                 is version {VERSION}.",
                daemon.socket_path.display()
            )
        );
        daemon.stop();

        let relative = ServeEnv {
            state_dir: Some("relative/state".into()),
            ..ServeEnv::default()
        };
        let err = reach_bot_server(&relative, &bot_client_hello(&relative, &tmp.path)).unwrap_err();
        assert!(
            err.starts_with(r#"CCTING_STATE_DIR must be an absolute path (it is "relative/state")"#),
            "{err}"
        );
    }
}
