use super::test_request_edges;
use crate::synthesis::layer_fixture_tests::{assert_layer_matches_full, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_layer_path_reach_test_request() {
    for (request, route) in [
        ("$this->getJson('api/songs');", "GET /api/songs"),
        ("$this->postJson('api/songs');", "POST /api/songs"),
    ] {
        let mut graph = Fixture::default();
        let test = "tests/Feature/SongTest.php";
        let api = "routes/api.php";
        graph.ctx.add_file(test, request);
        graph.ctx.add_file(api, "");
        graph.ctx.add_node(node("test", NodeKind::File, test, test, test, Language::Php, 1));
        graph.ctx.add_node(node("songs", NodeKind::Route, route, route, api, Language::Php, 1));
        let edges = test_request_edges(&graph, &graph.ctx);
        let pairs: Vec<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
        assert_eq!(pairs, [("test", "songs")], "{request}");
        assert_layer_matches_full(&graph, &[test]);
    }
}
