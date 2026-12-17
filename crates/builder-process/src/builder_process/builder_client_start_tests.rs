// codechi:test rit
use std::time::Duration;

use super::builder_client_test_support::{script, ANSWERING};
use super::BuilderClient;
use ::builder::EnsureOutcome;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn the_builder_runs_as_a_child_and_its_answers_come_back() {
        let (options, _) = script(ANSWERING);
        let client = BuilderClient::start(options);
        let pid = client.pid().expect("a child runs");
        assert_ne!(pid, std::process::id());
        assert_eq!(client.ensure("/x/r/src", None), EnsureOutcome::Ready { root: "/x/r".into() });
        assert_eq!(client.sync_result("/x/r"), Err(WatchSyncError::LockUnavailable("held elsewhere".into())));
        client.stop();
    }

    #[test]
    fn a_builder_that_cannot_start_is_retried_and_requests_answer_as_failed() {
        let (mut options, logged) = script("");
        options.program = "/nonexistent/tessera".into();
        options.timings.up_wait = Duration::from_millis(1);
        let client = BuilderClient::start(options);
        assert_eq!(client.pid(), None);
        assert!(logged.wait_for("could not start the index builder", 2), "tried again after the backoff");
        assert_eq!(client.ensure("/x/r", None), EnsureOutcome::NoIndex { worktree: None, unbuilt: None });
        assert!(logged.wait_for("ensure of /x/r failed: the index builder is not running", 1));
        assert_eq!(client.sync_result("/x/r"), Err(WatchSyncError::Failed("the index builder is not running".into())));
        client.caught_up("/x/r");
        client.release("/x/r");
    }

    #[test]
    fn a_builder_that_exits_is_started_again() {
        let (options, logged) = script(r#"printf '{"op":"ready","pid":%s}\n' $$"#);
        let client = BuilderClient::start(options);
        assert!(logged.wait_for("exited (exit status: 0); restarting", 3), "each exit is followed by a new builder");
        client.stop();
    }
}
