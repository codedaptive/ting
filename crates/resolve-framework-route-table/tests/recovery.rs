//! An interrupted rebuild leaves the old routes intact until a successful retry.

use resolve_base_model::test_support::node;
use resolve_framework_href::parse_href_expression;
use resolve_framework_route_table::{add_route_to, cached_table, destinations_for_href, RouteTable};
use shared_model::{Language, Node, NodeKind};
use std::sync::Mutex;

fn route(id: &str) -> Node {
    node(id, NodeKind::Route, id, id, "src/routes/+page.svelte", Language::Svelte, 1)
}

#[test]
fn poisoned_cache_recovers_and_reuses_the_rebuilt_table() {
    let cache = Mutex::new((vec![route("/a")], "old"));
    let interrupted = std::panic::catch_unwind(|| {
        drop(cached_table(&cache, vec![route("/b")], |_| panic!("interrupted rebuild")));
    });
    assert!(interrupted.is_err() && cache.is_poisoned());
    let rebuilt = cached_table(&cache, vec![route("/b")], |_| "rebuilt");
    assert_eq!(rebuilt.1, "rebuilt");
    drop(rebuilt);
    let same = cached_table(&cache, vec![route("/b")], |_| panic!("routes did not change"));
    assert_eq!(same.1, "rebuilt");
}

#[test]
fn malformed_percent_segments_stay_literal_and_keep_arm_order() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/100%", route("percent"));
    add_route_to(&mut table, "/%+1", route("plus"));
    let href = parse_href_expression("cond ? '/100%' : '/%+1'").unwrap();
    let out = destinations_for_href(&href, &table);
    assert_eq!(out.iter().map(|d| d.node.id.as_str()).collect::<Vec<_>>(), ["percent", "plus"]);
}
