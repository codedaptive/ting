// codechi:test zut
use super::window_should_run;

const MIN: u64 = 60_000;
const DAY: u64 = 24 * 60 * MIN;

#[test]
fn due_requires_both_day_and_quiet() {
    assert!(!window_should_run(Some(DAY), DAY, DAY, 2 * DAY - 1));
    assert!(!window_should_run(Some(DAY), DAY, 2 * DAY - 29 * MIN, 2 * DAY));
    assert!(window_should_run(Some(DAY), DAY, 2 * DAY - 30 * MIN, 2 * DAY));
}

#[test]
fn overdue_at_start_waits_for_quiet_unless_past_cap() {
    let start = 50 * DAY;
    assert!(!window_should_run(Some(start - 30 * 60 * MIN), start, start, start));
    assert!(window_should_run(Some(start - 49 * 60 * MIN), start, start, start));
}

#[test]
fn no_record_is_due_at_start_but_capped_one_day_after_start() {
    let start = DAY;
    assert!(!window_should_run(None, start, start, start));
    assert!(window_should_run(None, start, start, start + 30 * MIN));
    assert!(window_should_run(None, start, 2 * DAY, 2 * DAY));
}

#[test]
fn cap_overrides_fresh_call_at_48_hours() {
    assert!(!window_should_run(Some(DAY), DAY, 3 * DAY - 1, 3 * DAY - 1));
    assert!(window_should_run(Some(DAY), DAY, 3 * DAY, 3 * DAY));
}
