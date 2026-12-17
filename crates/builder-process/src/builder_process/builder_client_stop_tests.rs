// codechi:test zit
use std::time::{Duration, Instant};

use super::builder_client_test_support::{script, ANSWERING};
use super::BuilderClient;
use ::builder::EnsureOutcome;

mod integration {
    use super::*;

    #[test]
    fn stop_closes_the_builders_stdin_waits_for_its_exit_and_nothing_restarts() {
        let (options, logged) = script(ANSWERING);
        let client = BuilderClient::start(options);
        assert!(client.pid().is_some());
        client.ensure("/x/r", None);
        client.stop();
        assert_eq!(client.pid(), None, "the builder exited within the stop wait");
        assert_eq!(logged.count("restarting"), 0, "no restart after stop");
        let started = Instant::now();
        assert_eq!(client.ensure("/x/r", None), EnsureOutcome::NoIndex { worktree: None, unbuilt: None });
        assert!(started.elapsed() < Duration::from_secs(5), "a stopped client answers at once");
        client.stop();
    }

    #[test]
    fn a_request_waiting_when_the_client_stops_fails() {
        let (options, _) = script(r#"printf '{"op":"ready","pid":1}\n'; while read -r line; do :; done"#);
        let client = std::sync::Arc::new(BuilderClient::start(options));
        let asking = client.clone();
        let waiting = std::thread::spawn(move || asking.sync_result("/x/r"));
        {
            let mut state = client.shared.lock();
            while state.pending.is_empty() {
                state = client.shared.wait(state, Duration::from_secs(1));
            }
        }
        client.stop();
        let answer = waiting.join().unwrap();
        assert!(answer.is_err(), "{answer:?}");
    }
}
