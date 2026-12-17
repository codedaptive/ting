// codechi:test rit
use super::raced_fresh_wait::raced_fresh_wait;
use server_core::protocol::{FreshSyncError, FreshSyncRace};
use std::{cell::Cell, collections::VecDeque, sync::mpsc, time::Duration};
use tool_support::checkpoint::FreshWait;

/// Runs the wait from clock 100 with a 1000 ms bound and a 250 ms poll: the wait, whether a still-running sync was
/// handed back, and the time each race was passed. A race answering `StillRunning` took the whole time it was passed.
fn run(pending: &[Option<usize>], races: Vec<FreshSyncRace>) -> (FreshWait, bool, Vec<Duration>) {
    let mut pending: VecDeque<_> = pending.iter().copied().collect();
    let mut races: VecDeque<_> = races.into();
    let clock = Cell::new(100);
    let mut passed = Vec::new();
    let outcome = raced_fresh_wait(
        &mut || pending.pop_front().expect("unexpected measure"),
        &mut |left| {
            passed.push(left);
            let race = races.pop_front().expect("unexpected race");
            if matches!(race, FreshSyncRace::StillRunning(_)) {
                clock.set(clock.get() + u64::try_from(left.as_millis()).unwrap());
            }
            race
        },
        1000,
        250,
        &|| clock.get(),
        &mut |ms| clock.set(clock.get() + ms),
    );
    assert!(pending.is_empty(), "unconsumed measurements");
    assert!(races.is_empty(), "unconsumed races");
    (outcome.wait, outcome.settled.is_some(), passed)
}

fn wait(pending: Option<usize>, waited_ms: u64, timed_out: bool, sync_error: Option<&str>) -> FreshWait {
    FreshWait { pending, waited_ms, timed_out, sync_error: sync_error.map(String::from) }
}

#[test]
fn zut_raced_fresh_wait_ends_on_each_race_answer() {
    let ms = Duration::from_millis;
    let (_running, still_running) = mpsc::channel();
    let rows: Vec<(&str, Vec<Option<usize>>, Vec<FreshSyncRace>, (FreshWait, bool, Vec<Duration>))> = vec![
        ("a sync done in time", vec![Some(2), Some(0)], vec![FreshSyncRace::Done(Ok(2))], (wait(Some(0), 0, false, None), false, vec![ms(1000)])),
        ("a failed sync ends the wait", vec![Some(2), Some(1)], vec![FreshSyncRace::Done(Err(FreshSyncError::Failed("boom".into())))],
            (wait(Some(1), 0, false, Some("boom")), false, vec![ms(1000)])),
        ("a sync still running ends timed out and is handed back", vec![Some(2), Some(1)], vec![FreshSyncRace::StillRunning(still_running)],
            (wait(Some(1), 1000, true, None), true, vec![ms(1000)])),
    ];
    for (case, pending, races, expected) in rows {
        assert_eq!(run(&pending, races), expected, "{case}");
    }
}
