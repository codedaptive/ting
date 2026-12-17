//! `http_routes`: the graph's HTTP routes as method and segments (fork 4fdda779, tier-synthesizer.ts:377-409).

use shared_text::is_js_whitespace as is_js_space;
use resolve_synthesis_graph::SynthesisGraph;
use ::shared_model::NodeKind;
use ::shared_model::Node;

/// The verbs a route's name may start with; `ALL` and `ANY` take every method (4fdda779 :60).
const HTTP_VERBS: [&str; 9] = [
    "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "ALL", "ANY",
];

/// Every route node named `METHOD /path` with a known verb and a path from the root, in the graph's order
/// (4fdda779 :397-409).
pub(crate) fn http_routes(graph: &dyn SynthesisGraph) -> Vec<HttpRoute> {
    graph
        .nodes_of_kind(NodeKind::Route)
        .into_iter()
        .filter_map(|node| {
            let space = node.name.find(' ').filter(|&space| space > 0)?;
            let method = node.name[..space].to_uppercase();
            let path = node.name[space + 1..].trim_matches(is_js_space);
            if !HTTP_VERBS.contains(&method.as_str()) || !path.starts_with('/') {
                return None;
            }
            let segs = path
                .split('/')
                .filter(|seg| !seg.is_empty())
                .map(String::from)
                .collect();
            Some(HttpRoute { node, method, segs })
        })
        .collect()
}

/// A route node read as `METHOD /path`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HttpRoute {
    /// The route node.
    pub(crate) node: Node,
    /// The upper-cased method, one of the HTTP verbs.
    pub(crate) method: String,
    /// The path's non-empty `/`-separated segments, as written (`{id}`, `:id`).
    pub(crate) segs: Vec<String>,
}
