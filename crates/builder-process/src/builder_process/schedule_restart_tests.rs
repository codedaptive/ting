// codechi:test zit
use std::time::{Duration, Instant};

use super::client_state::ClientState;
use super::schedule_restart::schedule_restart;
use super::BuilderClientTimings;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn quick_failures_double_the_wait_up_to_the_maximum() {
    let timings = BuilderClientTimings::default();
    let mut state = ClientState::new(timings.restart_min);
    let now = Instant::now();
    let mut delays = Vec::new();
    for _ in 0..7 {
        schedule_restart(&mut state, Some(ms(50)), now, &timings);
        delays.push(state.restart_at.take().unwrap() - now);
    }
    assert_eq!(delays, vec![ms(200), ms(400), ms(800), ms(1600), ms(3200), ms(5000), ms(5000)]);
}

#[test]
fn a_stable_run_starts_the_backoff_over() {
    let timings = BuilderClientTimings::default();
    let mut state = ClientState::new(timings.restart_min);
    state.backoff = ms(3200);
    let now = Instant::now();
    schedule_restart(&mut state, Some(timings.stable_run), now, &timings);
    assert_eq!(state.restart_at, Some(now + ms(200)));
    assert_eq!(state.backoff, ms(400));
}

#[test]
fn a_spawn_that_failed_keeps_the_backoff_growing() {
    let timings = BuilderClientTimings::default();
    let mut state = ClientState::new(timings.restart_min);
    state.backoff = ms(800);
    let now = Instant::now();
    schedule_restart(&mut state, None, now, &timings);
    assert_eq!(state.restart_at, Some(now + ms(800)));
}

#[test]
fn nothing_is_scheduled_while_stopping_or_already_scheduled() {
    let timings = BuilderClientTimings::default();
    let mut state = ClientState::new(timings.restart_min);
    let now = Instant::now();
    state.stopping = true;
    schedule_restart(&mut state, None, now, &timings);
    assert_eq!(state.restart_at, None);
    state.stopping = false;
    state.restart_at = Some(now + ms(5));
    schedule_restart(&mut state, None, now, &timings);
    assert_eq!(state.restart_at, Some(now + ms(5)));
    assert_eq!(state.backoff, ms(200), "the backoff is untouched");
}
