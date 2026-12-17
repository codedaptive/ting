// codechi:test zut
use super::is_stale_record_lock;
use std::time::Duration;

#[test]
fn own_pid_is_stale_even_if_alive_and_new() {
    assert!(is_stale_record_lock("42\n2026-11-12T00:00:00Z", Duration::ZERO, 42, &|_| true));
}

#[test]
fn dead_other_pid_is_stale_even_if_new() {
    assert!(is_stale_record_lock("51\n2026-11-12T00:00:00Z", Duration::ZERO, 42, &|pid| pid != 51));
}

#[test]
fn live_other_pid_is_not_stale_even_if_old() {
    assert!(!is_stale_record_lock("51\n2026-11-12T00:00:00Z", Duration::from_secs(100), 42, &|pid| pid == 51));
}

#[test]
fn malformed_pid_is_stale_only_when_older_than_ten_seconds() {
    for raw in ["", "abc", "0", "-5", "12x", "4294967296", "+12", " 12"] {
        assert!(!is_stale_record_lock(raw, Duration::from_secs(10), 42, &|_| false), "{raw:?} at threshold");
        assert!(is_stale_record_lock(raw, Duration::from_millis(10_001), 42, &|_| true), "{raw:?} past threshold");
    }
}

#[test]
fn pid_is_parsed_only_from_first_line() {
    assert!(!is_stale_record_lock("51\nnot a pid", Duration::from_secs(100), 42, &|pid| pid == 51));
    assert!(is_stale_record_lock("abc\n51", Duration::from_secs(11), 42, &|_| true));
}
