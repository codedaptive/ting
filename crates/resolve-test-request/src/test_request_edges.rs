//! `test_request_edges`: edges from a test's request to the route it reaches (fork 4fdda779,
//! tier-synthesizer.ts:1179-1218).
//!
//! Spring and Laravel tests reach a controller by URL, never by a call (MockMvc's `perform(post("/owners/new"))`,
//! WebTestClient, TestRestTemplate, RestAssured, Laravel's `$this->postJson('api/me')`). Without an edge every
//! controller those suites exercise reads as untested, since "tested" walks callers (4fdda779 :905-918).

use std::collections::{HashMap, HashSet};

use crate::collect_test_requests::collect_test_requests;
use crate::http_routes::http_routes;
use crate::is_test_request_file::is_test_request_file;
use crate::match_http::match_http;
use crate::http_routes::HttpRoute;
use crate::test_site::TestSite;
use resolve_synthesis_graph::SynthesisGraph;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Edge, EdgeKind, Provenance};

/// One `calls` edge per (test, route) pair, the first request found winning: from the test method (the file, for a
/// top-level Pest call) to the one route its request's method and path match. Reads every Java, Kotlin and PHP test
/// file in `get_all_files` order; nothing when the graph has no HTTP route (4fdda779 :1179-1218).
pub fn test_request_edges(graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let routes = http_routes(graph);
    if routes.is_empty() {
        return Vec::new();
    }
    let mut helpers = HashMap::new();
    let sites: Vec<TestSite> = ctx
        .get_all_files()
        .iter()
        .filter(|file| is_test_request_file(file))
        .flat_map(|file| collect_test_requests(ctx, file, &mut helpers))
        .collect();
    let mut seen = HashSet::new();
    sites
        .into_iter()
        .filter_map(|site| {
            let route = match_http(&site.method, &site.segs, &routes)?;
            seen.insert(format!("{}>{}", site.from.id, route.node.id))
                .then(|| edge(site, route))
        })
        .collect()
}

fn edge(site: TestSite, route: &HttpRoute) -> Edge {
    Edge {
        source: site.from.id,
        target: route.node.id.clone(),
        kind: EdgeKind::Calls,
        line: Some(site.line),
        column: Some(site.column),
        provenance: Some(Provenance::Heuristic),
        metadata: Some(serde_json::Map::from_iter([
            ("synthesizedBy".to_string(), "test-request".into()),
            ("channel".to_string(), "http".into()),
            ("callee".to_string(), site.callee.into()),
            ("method".to_string(), site.method.into()),
            ("href".to_string(), site.display.into()),
            (
                "registeredAt".to_string(),
                format!("{}:{}", route.node.file_path, route.node.start_line).into(),
            ),
        ])),
    }
}
