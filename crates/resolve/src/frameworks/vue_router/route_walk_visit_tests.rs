// codechi:test zit
use super::route_walk::RouteWalk;
use std::collections::HashSet;

// Fork vue-router.ts:144-182.
#[test]
fn zut_visit_joins_relative_child_and_deduplicates_its_path_and_name() {
    let source = "{ path: 'users/', name: 'users', component: Users }";
    let mut walk = RouteWalk { safe: source, out: vec![], seen: HashSet::new() };
    walk.visit(0..source.len() - 1, Some("/admin"), &[], 1);
    walk.visit(0..source.len() - 1, Some("/admin"), &[], 1);
    assert_eq!(walk.out.len(), 1);
    assert_eq!(walk.out[0].path, "/admin/users");
    assert_eq!(walk.out[0].name.as_deref(), Some("users"));
    assert_eq!(walk.out[0].component.as_deref(), Some("Users"));
}
