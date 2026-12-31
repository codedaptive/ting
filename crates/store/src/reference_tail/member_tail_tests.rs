// codechi:test zut
//! `member_tail`: the fork's `MEMBER_TAIL_SQL` values, computed in Rust.

use super::member_tail;

#[test]
fn is_what_follows_the_last_dot() {
    let cases = [
        ("store.get", "get"),
        ("LogAPI.getVisitOverview().then", "then"),
        ("a.b.c.d", "d"),
        ("$el.$on", "$on"),
        ("café.größe", "größe"),
    ];
    for (name, expected) in cases {
        assert_eq!(member_tail(name), expected, "{name}");
    }
}

#[test]
fn a_name_without_a_dot_is_its_own_tail() {
    assert_eq!(member_tail("helper"), "helper");
    assert_eq!(member_tail(""), "");
}

#[test]
fn a_trailing_dot_leaves_an_empty_tail_as_the_sql_does() {
    // substr(name, length(rtrim(name, <non-dot chars>)) + 1): rtrim keeps a trailing dot, so the substring is empty.
    assert_eq!(member_tail("a."), "");
}
