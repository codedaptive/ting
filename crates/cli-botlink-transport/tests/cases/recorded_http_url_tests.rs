use crate::test_daemon::start;
use cli_botlink_transport::recorded_http_url;
use cli_botlink_args::LocalHttpUrl;
use ::cli_support_server::ServeEnv;
use ::shared::test_support::TempDir;

mod integration {
    use super::*;

    // The server is of this version, so it is reached, not started: a start would run `current_exe()`, which here
    // is the test harness.
    #[test]
    fn zit_the_recorded_port_of_the_reached_server_is_the_url() {
        let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let tmp = TempDir::new("bot-recorded-url");
        let ours = tmp.path.join("ours");
        let daemon = start(&ours, env!("CARGO_PKG_VERSION"));
        let port = daemon.http_port.expect("the test server serves HTTP");
        let env = ServeEnv {
            state_dir: Some(ours.display().to_string()),
            ..ServeEnv::default()
        };
        assert_eq!(
            recorded_http_url(&env, &tmp.path),
            Ok(LocalHttpUrl {
                host: "127.0.0.1".to_string(),
                port,
                path: "/mcp".to_string(),
            })
        );
        daemon.stop();
    }
}
