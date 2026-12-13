use resolve_base_cache::cached_regex::cached_regex;
use std::sync::Arc;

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
fn matches_require_a_valid_expression() {
    use resolve_base_cache::has_match;
    assert!(has_match("^foo", "foobar"));
    assert!(!has_match("^foo", "barfoo"));
    assert!(!has_match("(", "("));
}

#[test]
fn captures_preserve_positions_and_optional_groups() {
    use resolve_base_cache::owned_captures;
    assert_eq!(owned_captures("(a)?(b)", "bc").unwrap(), ["b", "", "b"]);
    assert_eq!(owned_captures("()", ""), Some(vec![String::new(), String::new()]));
    assert_eq!(owned_captures("(", ""), None);
    assert_eq!(owned_captures("^z", "abc"), None);
}
