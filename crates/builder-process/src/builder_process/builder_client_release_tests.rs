// codechi:test zit
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use super::apply_message::apply_message;

use super::build_ask::BuildAsk;
use super::builder_client_test_support::{script, ANSWERING};
use super::client_shared::ClientShared;
use super::BuilderClient;

// Finite scheduling headroom, not a measured loaded worst case; successful waits return on their events.
// Setup retains script's 10 s up_wait and ensure_timeout, so prolonged starvation can still fail setup.
/// Twice the observation: a reply must return without waiting out this injected release bound.
const ANSWERED_BOUND: Duration = Duration::from_secs(180);
/// The outer completion observation, strictly inside the answered release bound.
const ANSWERED_OBSERVATION: Duration = Duration::from_secs(90);
/// A short, positive RPC timeout, distinct from the unanswered test's outer observation.
const UNANSWERED_BOUND: Duration = Duration::from_millis(50);
/// Separate finite budgets for unanswered completion and the child's release-read marker.
const UNANSWERED_OBSERVATION: Duration = Duration::from_secs(90);

fn wait_for_release_read(shared: &ClientShared, budget: Duration) -> bool {
    let deadline = Instant::now() + budget;
    let mut state = shared.lock();
    loop {
        // Check the marker first, even at the deadline; wakes can be unrelated or spurious.
        if state.fresh.contains_key(&("/release-read".to_string(), None)) {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        state = shared.wait(state, deadline - now);
    }
}

#[test]
fn an_already_read_release_is_observed_with_zero_budget() {
    let shared = ClientShared::new(script("").0);
    apply_message(
        &mut shared.lock(),
        serde_json::from_str(
            r#"{"op":"freshness","state":{"root":"/release-read","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}"#,
        )
        .unwrap(),
    );
    assert!(wait_for_release_read(&shared, Duration::ZERO));
}

#[test]
fn an_absent_release_marker_is_not_observed_with_zero_budget() {
    assert!(!wait_for_release_read(&ClientShared::new(script("").0), Duration::ZERO));
}

#[test]
fn release_observations_have_finite_headroom() {
    let floor = Duration::from_secs(90);
    assert!(
        ANSWERED_OBSERVATION >= floor,
        "an answered release is observed for at least 90 s, got {:?}",
        ANSWERED_OBSERVATION
    );
    assert!(
        ANSWERED_OBSERVATION < ANSWERED_BOUND,
        "an answered release is observed inside its configured bound, got {:?} against {:?}",
        ANSWERED_OBSERVATION,
        ANSWERED_BOUND
    );
    assert!(
        UNANSWERED_OBSERVATION >= floor,
        "an unanswered release is observed for at least 90 s, got {:?}",
        UNANSWERED_OBSERVATION
    );
    assert!(
        UNANSWERED_BOUND > Duration::ZERO && UNANSWERED_BOUND * 10 <= UNANSWERED_OBSERVATION,
        "an unanswered release times out far below its observation, got {:?} against {:?}",
        UNANSWERED_BOUND,
        UNANSWERED_OBSERVATION
    );
}

mod integration {
    use super::*;

    #[test]
    fn a_released_root_is_forgotten_and_the_builder_told() {
        // Put the in-flight own-root push before the reply: stdout order places release's final cleanup after it.
        let answering = ANSWERING.replace(
            "  case \"$line\" in",
            r#"  case "$line" in
    *'"op":"release"'*) printf '{"op":"freshness","state":{"root":"/x/r","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}\n{"id":%s,"ok":true}\n' "$id";;"#,
        );
        let (mut options, _) = script(&answering);
        options.timings.stop_wait = ANSWERED_BOUND;
        let client = Arc::new(BuilderClient::start(options));
        client.ensure("/x/r", None);
        let initially_fresh = client.freshness("/x/r").is_some();
        let (done, observed) = mpsc::channel();
        let releasing = client.clone();
        let worker = std::thread::spawn(move || {
            let started = Instant::now();
            releasing.release("/x/r");
            let _ = done.send(started.elapsed());
        });
        let completed = observed.recv_timeout(ANSWERED_OBSERVATION);
        let (forgotten, no_pending, next_id) = {
            let state = client.shared.lock();
            (
                state.held.is_empty() && state.building.is_empty() && state.fresh.is_empty(),
                state.pending.is_empty(),
                state.next_id,
            )
        };
        // Keep failure observations too: stop wakes a stuck release, and join precedes every assertion.
        client.stop();
        worker.join().unwrap();
        assert!(initially_fresh, "ensure seeded the root's freshness");
        let elapsed = completed.expect("an answered release must complete within its observation");
        assert!(elapsed < ANSWERED_BOUND, "a reply must return before the configured release bound, got {elapsed:?}");
        assert!(forgotten, "held, building and in-flight freshness are forgotten");
        assert!(no_pending);
        assert_eq!(next_id, 3, "the release went to the builder");
    }

    #[test]
    fn an_alive_builder_that_never_answers_release_is_bounded() {
        // A timeout can precede the child's read, and later freshness is accepted. Send only the separate marker;
        // the answered fixture covers an own-root push ordered before release's final cleanup.
        let unanswered = ANSWERING.replace(
            "  case \"$line\" in",
            r#"  case "$line" in
    *'"op":"release"'*) printf '{"op":"freshness","state":{"root":"/release-read","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}\n';;"#,
        );
        let (mut options, _) = script(&unanswered);
        // Keep the RPC bound short; the outer channel wait separately allows scheduling delay.
        options.timings.stop_wait = UNANSWERED_BOUND;
        let client = Arc::new(BuilderClient::start(options));
        client.ensure("/x/r", None);
        let initially_fresh = client.freshness("/x/r").is_some();
        client.shared.lock().building.push((("/x/r".into(), None), BuildAsk { open: false, project_path: "/x/r".into(), anchor_root: None, folder: None }));
        let (done, observed) = mpsc::channel();
        let releasing = client.clone();
        let worker = std::thread::spawn(move || {
            releasing.release("/x/r");
            let _ = done.send(());
        });
        let completed = observed.recv_timeout(UNANSWERED_OBSERVATION).is_ok();
        let read = wait_for_release_read(&client.shared, UNANSWERED_OBSERVATION);
        let (alive, forgotten, no_pending, late_reply_ignored) = {
            let mut state = client.shared.lock();
            let forgotten = state.held.is_empty() && state.building.is_empty() && !state.fresh.contains_key(&("/x/r".to_string(), None));
            let no_pending = state.pending.is_empty();
            apply_message(&mut state, serde_json::from_str(r#"{"id":2,"ok":true}"#).unwrap());
            (state.up, forgotten, no_pending, state.pending.is_empty())
        };
        // Stop and join before asserting: an unbounded release is woken even when the observation fails.
        client.stop();
        worker.join().unwrap();
        assert!(initially_fresh, "ensure seeded the root's freshness");
        assert!(read && alive, "the builder read release and stayed alive without replying");
        assert!(completed, "release must return within the observation after its injected 50 ms bound");
        assert!(forgotten, "held, building and initial freshness are forgotten");
        assert!(no_pending, "a timed-out release must remove its pending RPC");
        assert!(late_reply_ignored, "a reply after the bound must not recreate a pending RPC");
    }

    #[test]
    fn a_builder_that_is_down_is_not_waited_for() {
        let (mut options, _) = script("");
        options.program = "/nonexistent/tessera".into();
        options.timings.up_wait = Duration::from_secs(60);
        let client = BuilderClient::start(options);
        {
            let mut state = client.shared.lock();
            state.held.insert(("/x/r".into(), None), ("/x/r".into(), None));
            state.building.push((("/x/r".into(), None), BuildAsk { open: false, project_path: "/x/r".into(), anchor_root: None, folder: None }));
        }
        let started = Instant::now();
        client.release("/x/r");
        let elapsed = started.elapsed();
        let (forgotten, no_pending, next_id) = {
            let state = client.shared.lock();
            (
                state.held.is_empty() && state.building.is_empty() && state.fresh.is_empty(),
                state.pending.is_empty(),
                state.next_id,
            )
        };
        client.stop();
        assert!(elapsed < Duration::from_secs(30));
        assert!(forgotten);
        assert!(no_pending);
        assert_eq!(next_id, 1, "a down builder is sent no release RPC");
    }
}
