// codechi:test zit
//! `match_http` (4fdda779 tier-synthesizer.ts:411-461).

use super::http_routes;
use super::match_http;
use super::route_graph_fixture::{route, RouteGraph};

#[test]
fn zut_match_http_picks_the_one_best_route() {
    let routes = http_routes(&RouteGraph(vec![
        route("lit", "GET /products/top", 1),
        route("param", "GET /products/{id}", 2),
        route("post", "POST /products", 3),
        route("all", "ALL /any", 4),
        route("catch", "GET /files/*", 5),
        route("tie1", "GET /tie/{a}", 6),
        route("tie2", "GET /tie/:b", 7),
        route("opt", "GET /opt/id?", 8),
    ]));
    for (method, segs, expected) in [
        ("GET", vec!["products", "top"], Some("lit")),
        ("GET", vec!["products", "*"], Some("param")),
        ("GET", vec!["products", "42"], Some("param")),
        ("POST", vec!["products"], Some("post")),
        ("GET", vec!["products"], None),
        ("DELETE", vec!["any"], Some("all")),
        ("GET", vec!["files", "a", "b"], Some("catch")),
        ("GET", vec!["files"], None),
        ("GET", vec!["tie", "x"], None),
        ("GET", vec!["opt", "7"], Some("opt")),
        ("GET", vec!["products", "top", "x"], None),
    ] {
        let segs: Vec<String> = segs.into_iter().map(String::from).collect();
        let found = match_http(method, &segs, &routes).map(|r| r.node.id.as_str());
        assert_eq!(found, expected, "{method} {segs:?}");
    }
}
