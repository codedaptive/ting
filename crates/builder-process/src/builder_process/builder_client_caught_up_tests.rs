// codechi:test zit
use std::time::{Duration, Instant};

use super::builder_client_test_support::{script, ANSWERING};
use super::BuilderClient;

mod integration {
    use super::*;

    #[test]
    fn a_root_not_held_returns_at_once_without_asking() {
        let (mut options, _) = script("");
        options.program = "/nonexistent/tessera".into();
        options.timings.up_wait = Duration::from_secs(60);
        let client = BuilderClient::start(options);
        let started = Instant::now();
        client.caught_up("/x/r");
        assert!(started.elapsed() < Duration::from_secs(30), "no wait for a builder that is not there");
    }

    #[test]
    fn a_held_root_is_asked_for_and_answered() {
        let (options, _) = script(ANSWERING);
        let client = BuilderClient::start(options);
        client.ensure("/x/r", None);
        client.caught_up("/x/r");
        assert!(client.shared.lock().pending.is_empty(), "the request was answered");
        assert_eq!(client.shared.lock().next_id, 3, "two requests went out");
    }
}
