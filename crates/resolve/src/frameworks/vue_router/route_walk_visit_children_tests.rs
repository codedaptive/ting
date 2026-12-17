// codechi:test zit
use super::{route_walk::RouteWalk, vue_layout::VueLayout};
use std::collections::HashSet;

// Fork vue-router.ts:159-173.
#[test]
fn zut_empty_child_path_claims_parent_address_and_inherits_layout() {
    let source = "children: [{ path: '', component: Home }]";
    let mut walk = RouteWalk { safe: source, out: vec![], seen: HashSet::new() };
    let layouts = [VueLayout { component: "Layout".into(), spec: None }];
    assert!(walk.visit_children(0, "/admin", &layouts, 0));
    assert_eq!(walk.out.len(), 1);
    assert_eq!(walk.out[0].path, "/admin");
    assert_eq!(walk.out[0].layouts[0].component, "Layout");
}

#[test]
fn zut_missing_children_array_does_not_claim_an_address() {
    let mut walk = RouteWalk { safe: "children: nope", out: vec![], seen: HashSet::new() };
    assert!(!walk.visit_children(0, "/admin", &[], 0));
    assert!(walk.out.is_empty());
}

const NONLITERAL_CHILDREN: &str = "{ path: '/first', component: First, children: importedChildren }, { path: '/second', component: Second, children: [{ path: 'nested', component: Nested }] }";

// Fork vue-router.ts:162 searches beyond the nonliteral children value.
#[test]
fn zut_fork_bug_nonliteral_children_walks_a_later_routes_array() {
    let mut walk = RouteWalk { safe: NONLITERAL_CHILDREN, out: vec![], seen: HashSet::new() };
    assert!(!walk.visit_children(36, "/first", &[], 0));
    assert_eq!(walk.out.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(), ["/first/nested"]);
}

/// The correct answer for the fork bug above: nonliteral children do not walk a later route's array.
#[test]
#[ignore = "fork bug (nonliteral children consume a later array, vue-router.ts:162-166 at 4fdda779): correct answer"]
fn zut_correct_nonliteral_children_do_not_walk_later_routes() {
    let mut walk = RouteWalk { safe: NONLITERAL_CHILDREN, out: vec![], seen: HashSet::new() };
    assert!(!walk.visit_children(36, "/first", &[], 0));
    assert!(walk.out.is_empty());
}

const TRAILING_CHILD: &str = "const routes = [{ path: '/admin', name: 'parent', component: Layout, children: [{ path: '/admin/', name: 'child', component: Child }] }]";

// Fork vue-router.ts:168-169 compares the unnormalized child path.
#[test]
fn zut_fork_bug_trailing_slash_child_does_not_claim_parent_address() {
    let entries = super::parse_vue_routes::parse_vue_routes(TRAILING_CHILD, "src/router/index.ts");
    assert_eq!(entries.iter().map(|e| (e.path.as_str(), e.name.as_deref())).collect::<Vec<_>>(), [("/admin", Some("child")), ("/admin", Some("parent"))]);
}

/// The correct answer for the fork bug above: the normalized child claims the parent's address.
#[test]
#[ignore = "fork bug (trailing slash child misses parent claim, vue-router.ts:168-169 at 4fdda779): correct answer"]
fn zut_correct_trailing_slash_child_suppresses_parent() {
    let entries = super::parse_vue_routes::parse_vue_routes(TRAILING_CHILD, "src/router/index.ts");
    assert_eq!(entries.iter().map(|e| (e.path.as_str(), e.name.as_deref())).collect::<Vec<_>>(), [("/admin", Some("child"))]);
}
