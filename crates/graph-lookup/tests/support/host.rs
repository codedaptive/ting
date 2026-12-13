//! `FakeLookupHost`: a `SymbolLookupHost` over a node list, with a stand-in for the full-text search.

use ::shared::Node;
use graph_lookup::SymbolLookupHost;

/// Nodes by exact name in list order, and a search that returns, in list order, the nodes whose name starts
/// with one of the query's words (ignoring case), at most `limit`, unless `search_override` gives the hits for a
/// query outright. Files whose path contains `.pb.` are generated.
pub(crate) struct FakeLookupHost {
    pub(crate) nodes: Vec<Node>,
    pub(crate) search_override: Vec<(String, Vec<Node>)>,
}

impl FakeLookupHost {
    pub(crate) fn new(nodes: Vec<Node>) -> FakeLookupHost {
        FakeLookupHost { nodes, search_override: Vec::new() }
    }
}

impl SymbolLookupHost for FakeLookupHost {
    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.nodes.iter().filter(|n| n.name == name).cloned().collect()
    }

    fn search_nodes(&self, query: &str, limit: usize) -> Vec<Node> {
        if let Some((_, hits)) = self.search_override.iter().find(|(q, _)| q == query) {
            return hits.clone();
        }
        let words: Vec<String> = query
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect();
        self.nodes
            .iter()
            .filter(|n| words.iter().any(|w| n.name.to_lowercase().starts_with(w.as_str())))
            .take(limit)
            .cloned()
            .collect()
    }

    fn generated_file_predicate(&self, _paths: &[String]) -> Box<dyn Fn(&str) -> bool + '_> {
        Box::new(|path: &str| path.contains(".pb."))
    }
}
