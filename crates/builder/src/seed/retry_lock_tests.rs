// codechi:test zut
use super::retry_lock;
use std::time::Duration;

#[test]
fn first_attempt_success_does_not_sleep() {
    let mut tries = 0;
    let mut sleeps = Vec::new();
    let result = retry_lock(5, Duration::from_millis(100), &mut || {
        tries += 1;
        Some("acquired")
    }, &mut |duration| sleeps.push(duration));
    assert_eq!(result, Some("acquired"));
    assert_eq!(tries, 1);
    assert_eq!(sleeps, Vec::<Duration>::new());
}

#[test]
fn third_attempt_success_sleeps_between_attempts() {
    let mut tries = 0;
    let mut sleeps = Vec::new();
    let result = retry_lock(5, Duration::from_millis(100), &mut || {
        tries += 1;
        if tries == 3 { Some("acquired") } else { None }
    }, &mut |duration| sleeps.push(duration));
    assert_eq!(result, Some("acquired"));
    assert_eq!(tries, 3);
    assert_eq!(sleeps, vec![Duration::from_millis(100); 2]);
}

#[test]
fn exhaustion_does_not_sleep_after_last_attempt() {
    let mut tries = 0;
    let mut sleeps = Vec::new();
    let result: Option<()> = retry_lock(5, Duration::from_millis(100), &mut || {
        tries += 1;
        None
    }, &mut |duration| sleeps.push(duration));
    assert_eq!(result, None);
    assert_eq!(tries, 5);
    assert_eq!(sleeps, vec![Duration::from_millis(100); 4]);
}

#[test]
fn zero_attempts_neither_tries_nor_sleeps() {
    let mut tries = 0;
    let mut sleeps = Vec::new();
    let result = retry_lock(0, Duration::from_millis(100), &mut || {
        tries += 1;
        Some("unexpected")
    }, &mut |duration| sleeps.push(duration));
    assert_eq!(result, None);
    assert_eq!(tries, 0);
    assert_eq!(sleeps, Vec::<Duration>::new());
}
