// codechi:test zit
use super::{add_route_to, routes_for_file, test_support::route, RootedRouteTable, RouteTable};

// Fork frameworks/expo-router.ts:550-569.
#[test]
fn zut_longest_matching_app_root_wins() {
    let mut root = RouteTable::default();
    add_route_to(&mut root, "/", route("root"));
    let mut nested = RouteTable::default();
    add_route_to(&mut nested, "/", route("nested"));
    let mut table = RootedRouteTable::default();
    table.by_root.insert("".into(), root);
    table.by_root.insert("apps/web/".into(), nested);
    assert_eq!(routes_for_file(&table, "apps/web/src/app.js").unwrap().exact.get("/").unwrap().id, "nested");
}

// Fork frameworks/expo-router.ts:556-569: a file under no app root has no routes.
#[test]
fn zut_file_outside_every_root_has_no_routes() {
    let mut table = RootedRouteTable::default();
    table.by_root.insert("apps/web/".into(), RouteTable::default());
    assert!(routes_for_file(&table, "apps/admin/src/app.js").is_none());
}
