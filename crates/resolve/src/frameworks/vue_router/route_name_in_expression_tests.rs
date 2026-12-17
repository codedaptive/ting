// codechi:test zut
use super::route_name_in_expression::route_name_in_expression;

// Fork vue-router.ts:312-319; __tests__/vue-router.test.ts:106-110.
#[test]
fn zut_reads_literal_route_names_from_objects() {
    assert_eq!(route_name_in_expression("{ name: \"login\" }"), Some("login".into()));
    assert_eq!(route_name_in_expression("{ name: 'profile', params: { username } }"), Some("profile".into()));
}

#[test]
fn zut_path_and_string_destinations_have_no_route_name() {
    assert_eq!(route_name_in_expression("{ path: '/', query }"), None);
    assert_eq!(route_name_in_expression("'/login'"), None);
}

// Fork vue-router.ts:313-319 searches nested text as well as the destination.
#[test]
fn zut_fork_bug_nested_query_name_is_read_as_route_name() {
    assert_eq!(route_name_in_expression("{ path: '/login', query: { name: 'home' } }"), Some("home".into()));
}

/// The correct answer for the fork bug above: a query name is not the destination's name.
#[test]
#[ignore = "fork bug (nested query name is treated as route name, vue-router.ts:313-319 at 4fdda779): correct answer"]
fn zut_correct_nested_query_name_is_not_a_route_name() {
    assert_eq!(route_name_in_expression("{ path: '/login', query: { name: 'home' } }"), None);
}
