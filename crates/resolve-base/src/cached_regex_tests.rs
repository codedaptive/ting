// codechi:test zit
use crate::cached_regex::cached_regex;
use std::sync::Arc;

#[test]
fn zut_regex_once_cached_valid_pattern_matches_and_preserves_text() {
    let regex = cached_regex(r"^a\.b$").unwrap();
    assert_eq!(regex.as_str(), r"^a\.b$");
    assert!(regex.is_match("a.b"));
    assert!(!regex.is_match("aXb"));
    assert!(!regex.is_match("xa.b"));
}

#[test]
fn zut_regex_once_cached_invalid_pattern_returns_none_each_time() {
    assert!(cached_regex("(").is_none());
    assert!(cached_regex("(").is_none());
}

#[test]
fn zut_regex_once_cached_same_pattern_shares_arc_on_one_thread() {
    let first = cached_regex("^reuse_this_pattern$").unwrap();
    let second = cached_regex("^reuse_this_pattern$").unwrap();
    assert!(Arc::ptr_eq(&first, &second));
}

#[test]
fn zut_cached_regex_repeated_pattern_outlives_a_flood_of_one_offs() {
    std::thread::spawn(|| {
        let fixed = cached_regex("^segment_fixed$").unwrap();
        assert!(Arc::ptr_eq(&fixed, &cached_regex("^segment_fixed$").unwrap()), "second lookup is a hit");
        let once = cached_regex("^segment_once$").unwrap();
        // 2,000 one-offs: past probation's 768, and past the whole cache's 1024 patterns.
        for i in 0..2_000 {
            cached_regex(&format!("^segment_flood_{i}$")).unwrap();
        }
        assert!(Arc::ptr_eq(&fixed, &cached_regex("^segment_fixed$").unwrap()), "a repeated pattern stays cached");
        assert!(!Arc::ptr_eq(&once, &cached_regex("^segment_once$").unwrap()), "a pattern seen once is flooded out");
    })
    .join()
    .unwrap();
}

#[test]
fn zut_regex_once_cached_patterns_still_match_after_capacity_is_exceeded() {
    let first = cached_regex("^early_pattern$").unwrap();
    for i in 0..600 {
        assert!(cached_regex(&format!("^distinct_{i}$")).unwrap().is_match(&format!("distinct_{i}")));
    }
    let early_again = cached_regex("^early_pattern$").unwrap();
    let late = cached_regex("^late_pattern$").unwrap();
    assert!(first.is_match("early_pattern"));
    assert!(early_again.is_match("early_pattern"));
    assert!(!early_again.is_match("late_pattern"));
    assert!(late.is_match("late_pattern"));
    assert!(!late.is_match("early_pattern"));
}
