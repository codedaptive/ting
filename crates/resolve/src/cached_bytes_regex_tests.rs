// codechi:test zut
use crate::cached_bytes_regex::cached_bytes_regex;
use std::sync::Arc;

#[test]
fn zut_cached_bytes_regex_valid_pattern_matches_and_preserves_text() {
    let regex = cached_bytes_regex(r"^a\.b$").unwrap();
    assert_eq!(regex.as_str(), r"^a\.b$");
    assert!(regex.is_match(b"a.b"));
    assert!(!regex.is_match(b"aXb"));
    assert!(!regex.is_match(b"xa.b"));
}

#[test]
fn zut_cached_bytes_regex_invalid_pattern_returns_none_each_time() {
    assert!(cached_bytes_regex("(").is_none());
    assert!(cached_bytes_regex("(").is_none());
}

#[test]
fn zut_cached_bytes_regex_same_pattern_shares_arc_on_one_thread() {
    let first = cached_bytes_regex("^reuse_this_bytes_pattern$").unwrap();
    let second = cached_bytes_regex("^reuse_this_bytes_pattern$").unwrap();
    assert!(Arc::ptr_eq(&first, &second));
}

#[test]
fn zut_cached_bytes_regex_distinct_patterns_keep_their_own_answers() {
    let foo = cached_bytes_regex(r"(?-u:\b)foo(?-u:\b)").unwrap();
    let bar = cached_bytes_regex(r"(?-u:\b)bar(?-u:\b)").unwrap();
    assert!(!Arc::ptr_eq(&foo, &bar));
    assert!(foo.is_match(b"x foo y"));
    assert!(!foo.is_match(b"x bar y"));
    assert!(bar.is_match(b"x bar y"));
    assert!(!bar.is_match(b"x foo y"));
}

#[test]
fn zut_cached_bytes_regex_evicts_after_capacity() {
    let first = cached_bytes_regex("^eviction_early_bytes$").unwrap();
    for i in 0..600 {
        cached_bytes_regex(&format!("^eviction_distinct_bytes_{i}$")).unwrap();
    }
    let early_again = cached_bytes_regex("^eviction_early_bytes$").unwrap();
    assert!(!Arc::ptr_eq(&first, &early_again));
    assert!(first.is_match(b"eviction_early_bytes"));
    assert!(early_again.is_match(b"eviction_early_bytes"));
}

#[test]
fn zut_cached_bytes_regex_patterns_still_match_after_capacity_is_exceeded() {
    let first = cached_bytes_regex("^early_bytes_pattern$").unwrap();
    for i in 0..600 {
        let regex = cached_bytes_regex(&format!("^bytes_distinct_{i}$")).unwrap();
        assert!(regex.is_match(format!("bytes_distinct_{i}").as_bytes()));
    }
    let early_again = cached_bytes_regex("^early_bytes_pattern$").unwrap();
    let late = cached_bytes_regex("^late_bytes_pattern$").unwrap();
    assert!(first.is_match(b"early_bytes_pattern"));
    assert!(early_again.is_match(b"early_bytes_pattern"));
    assert!(!early_again.is_match(b"late_bytes_pattern"));
    assert!(late.is_match(b"late_bytes_pattern"));
    assert!(!late.is_match(b"early_bytes_pattern"));
}

#[test]
fn zut_cached_bytes_regex_byte_class_matches_non_utf8_input() {
    // `(?-u:[^;=])` matches any single byte but `;` and `=`, so it compiles only as a byte regex.
    let regex = cached_bytes_regex(r"<((?-u:[^;=])*)>").unwrap();
    // 0xC3 opens a two-byte character the window cuts before its second byte: not UTF-8.
    let input: &[u8] = b"Map<K\xC3,V> x";
    let inner = regex.captures(input).and_then(|c| c.get(1)).unwrap();
    assert_eq!(inner.as_bytes(), b"K\xC3,V");
    assert!(!regex.is_match(b"Map<K=V>"));
}
