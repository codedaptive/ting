// codechi:test rit
//! `http_routes` (4fdda779 tier-synthesizer.ts:397-409).

use super::http_routes;
use super::route_graph_fixture::{route, RouteGraph};
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_http_routes_reads_method_and_segments() {
    let graph = RouteGraph(vec![
        route("r1", "GET /owners/{id}", 1),
        route("r2", "post /x", 2),
        route("r3", "FETCH /y", 3),
        route("r4", "GET y", 4),
        route("r5", " GET /z", 5),
        route("r6", "ANY  /any//path/ ", 6),
        route("r7", "GET", 7),
        node(
            "c1",
            NodeKind::Class,
            "GET /c",
            "GET /c",
            "a.php",
            Language::Php,
            8,
        ),
    ]);
    let read: Vec<_> = http_routes(&graph)
        .into_iter()
        .map(|r| (r.node.id, r.method, r.segs))
        .collect();
    let expected = [
        ("r1", "GET", vec!["owners", "{id}"]),
        ("r2", "POST", vec!["x"]),
        ("r6", "ANY", vec!["any", "path"]),
    ];
    assert_eq!(
        read,
        expected.map(|(id, method, segs)| (
            id.to_string(),
            method.to_string(),
            segs.into_iter().map(String::from).collect()
        ))
    );
}
