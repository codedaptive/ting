// codechi:test zut
//! `sqlite_like`: SQLite's LIKE without ESCAPE.

use super::sqlite_like::sqlite_like;

#[test]
fn percent_matches_any_run_and_underscore_one_character() {
    assert!(sqlite_like("%user%", "getUserName"));
    assert!(sqlite_like("get%", "get"));
    assert!(sqlite_like("%", ""));
    assert!(sqlite_like("g_t%", "getX"));
    assert!(!sqlite_like("g_t", "gt"));
    assert!(sqlite_like("%a%b%", "xaxxbx"));
    assert!(!sqlite_like("%a%b%", "xbxxax"));
    assert!(!sqlite_like("get%", "xget"));
}

#[test]
fn case_folds_for_ascii_letters_only() {
    assert!(sqlite_like("%USER%", "getuser"));
    assert!(!sqlite_like("%é%", "CAFÉ"));
    assert!(sqlite_like("%É%", "CAFÉ"));
}

#[test]
fn an_underscore_is_one_code_point_and_typed_wildcards_stay_wildcards() {
    assert!(sqlite_like("caf_", "café"));
    assert!(sqlite_like("_", "😀"));
    assert!(sqlite_like("%a_b%", "a-b"));
    assert!(sqlite_like("%50%%", "x50y"));
}
