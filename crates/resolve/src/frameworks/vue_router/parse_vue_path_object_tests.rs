// codechi:test zit
use super::parse_vue_path_object::parse_vue_path_object;
use crate::frameworks::HrefLiteral;

// Fork vue-router.ts:321-328.
#[test]
fn zut_path_object_returns_a_literal_without_query_or_hash() {
    assert_eq!(parse_vue_path_object("{ path: '/admin/users?tab=1#top', query: { a: 1 } }"), Some(HrefLiteral { path: "/admin/users".into(), display: "/admin/users?tab=1#top".into(), alternates: vec![] }));
}

#[test]
fn zut_name_and_plain_string_are_not_path_objects() {
    assert_eq!(parse_vue_path_object("{ name: 'login' }"), None);
    assert_eq!(parse_vue_path_object("'/login'"), None);
}

// Fork vue-router.ts:321-328 searches nested text as well as the destination.
#[test]
fn zut_fork_bug_nested_query_path_is_read_as_destination() {
    assert_eq!(parse_vue_path_object("{ query: { path: '/login' } }"), Some(HrefLiteral { path: "/login".into(), display: "/login".into(), alternates: vec![] }));
}

/// The correct answer for the fork bug above: a query path is not the destination's path.
#[test]
#[ignore = "fork bug (nested query path is treated as destination, vue-router.ts:321-328 at 4fdda779): correct answer"]
fn zut_correct_nested_query_path_is_not_a_destination() {
    assert_eq!(parse_vue_path_object("{ query: { path: '/login' } }"), None);
}
