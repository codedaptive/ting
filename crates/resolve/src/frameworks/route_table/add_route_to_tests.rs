// codechi:test zit
use super::{add_route_to, test_support::route, RouteTable};

// Fork frameworks/expo-router.ts:571-575.
#[test]
fn zut_first_claim_keeps_exact_address() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/a", route("first"));
    add_route_to(&mut table, "/a", route("second"));
    assert_eq!(table.exact.get("/a").unwrap().id, "first");
}

// Fork frameworks/expo-router.ts:571-575.
#[test]
fn zut_parameterized_address_is_added_to_dynamic_routes() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/article/:slug", route("article"));
    assert_eq!(table.dynamic.len(), 1);
    assert_eq!(table.dynamic[0].node.id, "article");
    assert_eq!(table.dynamic[0].segs, ["article", ":slug"]);
}
