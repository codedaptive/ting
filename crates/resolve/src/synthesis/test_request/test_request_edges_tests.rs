// codechi:test rit
//! `test_request_edges` on a Laravel suite (4fdda779 tier-synthesizer.ts:1179-1218); the store-backed Spring case is
//! the resolve integration test `synthesis_test_request`.

use super::route_graph_fixture::{route, RouteGraph};
use super::test_request_edges;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Edge, EdgeKind, Language, NodeKind, Provenance};

const SOURCE: &str = "<?php
class SongTest extends TestCase {
    public function test_index() {
        $this->getJson('api/songs');
        $this->getJson('api/songs?page=2');
        $this->postJson(\"api/songs/{$song->id}/like\");
    }
}
";

fn edge(
    target: &str,
    line: u32,
    callee: &str,
    method: &str,
    href: &str,
    registered_at: &str,
) -> Edge {
    Edge {
        source: "m1".into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        line: Some(line),
        column: Some(13),
        provenance: Some(Provenance::Heuristic),
        metadata: Some(serde_json::Map::from_iter([
            ("synthesizedBy".into(), "test-request".into()),
            ("channel".into(), "http".into()),
            ("callee".into(), callee.into()),
            ("method".into(), method.into()),
            ("href".into(), href.into()),
            ("registeredAt".into(), registered_at.into()),
        ])),
    }
}

#[test]
fn zut_test_request_edges_links_each_test_to_its_routes_once() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("tests/Feature/SongTest.php", SOURCE);
    ctx.add_file("app/SongClient.php", SOURCE);
    let mut method = node(
        "m1",
        NodeKind::Method,
        "test_index",
        "test_index",
        "tests/Feature/SongTest.php",
        Language::Php,
        3,
    );
    method.end_line = 7;
    ctx.add_node(method);
    let graph = RouteGraph(vec![
        route("r1", "GET /api/songs", 3),
        route("r2", "POST /api/songs/{song}/like", 4),
    ]);
    assert_eq!(
        test_request_edges(&graph, &ctx),
        vec![
            edge(
                "r1",
                4,
                "$this->getJson",
                "GET",
                "/api/songs",
                "routes/web.php:3"
            ),
            edge(
                "r2",
                6,
                "$this->postJson",
                "POST",
                "/api/songs/${…}/like",
                "routes/web.php:4"
            ),
        ]
    );
    assert_eq!(test_request_edges(&RouteGraph(vec![]), &ctx), vec![]);
}
