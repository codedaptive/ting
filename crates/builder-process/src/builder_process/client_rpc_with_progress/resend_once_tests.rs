// codechi:test zut
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::super::running_builder::RunningBuilder;
use super::resend_once::ResendOnce;
use super::ClientState;
use ::watch_sync::WatchSyncError;

const UP_WAIT: Duration = Duration::from_secs(8);

fn state(child: Option<u64>) -> ClientState {
    let mut state = ClientState::new(Duration::from_millis(1));
    state.child = child.map(|generation| {
        let stdin: Box<dyn Write + Send> = Box::new(std::io::sink());
        RunningBuilder { pid: 9, generation, stdin: Some(Arc::new(Mutex::new(stdin))), started_at: Instant::now() }
    });
    state.up = child.is_some();
    state
}

#[test]
fn a_removal_is_sent_to_one_more_builder_within_the_up_wait_and_then_given_up() {
    let now = Instant::now();
    let lost = || Some(WatchSyncError::Failed("left".into()));
    let rows = [
        ("its builder still runs", Some(1), false, None, None, false),
        ("its builder is gone, the next not yet up", None, false, None, None, false),
        ("the next did not come up within the up wait", None, false, Some(UP_WAIT), lost(), false),
        ("the next is up", Some(2), false, None, None, true),
        ("the next went too", Some(3), true, None, lost(), true),
    ];
    for (case, child, resent, lost_for, expected, resent_after) in rows {
        let mut once = ResendOnce::new("left".into());
        once.resent = resent;
        once.lost_at = lost_for.map(|ago| now - ago);
        let generation = if resent { 2 } else { 1 };
        assert_eq!(once.give_up(&state(child), generation, UP_WAIT, now), expected, "{case}");
        assert_eq!(once.resent, resent_after, "{case}");
    }
}
