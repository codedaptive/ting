// codechi:test rit
use std::sync::mpsc;
use std::time::Duration;

use super::process_event::ProcessEvent;
use super::start_until_stopped::start_until_stopped;
use ::builder::BuilderQueueError;

const WAIT: Duration = Duration::from_secs(60);
const RETRY: Duration = Duration::from_millis(1);

#[test]
fn a_signal_before_the_first_try_starts_nothing() {
    let (events, heard) = mpsc::channel();
    events.send(ProcessEvent::Signalled).unwrap();
    let mut tries = 0;
    let started = start_until_stopped(|| { tries += 1; Ok(()) }, &heard, WAIT, RETRY);
    assert_eq!(started.ok(), Some(None));
    assert_eq!(tries, 0);
}

#[test]
fn a_start_or_its_failure_passes_through() {
    let (_events, heard) = mpsc::channel();
    assert_eq!(start_until_stopped(|| Ok(7), &heard, WAIT, RETRY).ok(), Some(Some(7)));
    let failed = start_until_stopped(|| Err::<(), _>(BuilderQueueError::Kit("broken".into())), &heard, WAIT, RETRY);
    assert!(matches!(failed, Err(BuilderQueueError::Kit(message)) if message == "broken"));
}
