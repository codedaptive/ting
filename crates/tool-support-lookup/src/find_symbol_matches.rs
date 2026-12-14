//! `find_symbol_matches`: the definitions a `node` symbol names.

use graph::graph::go_package::GoPackageReader;
use graph::graph::symbol_lookup::{is_qualified_symbol, qualified_symbol_matches, SymbolLookupHost};
use tool_protocol::ProjectHandle;
use shared::Node;

/// The fork's `findSymbolMatches` (tools.ts): a bare name gives every exact-name definition (the complete index, so
/// a definition below any search cut can still be rendered or pinned by `file`/`line`), and with none the search's
/// single top hit (a file's basename, say); a qualified name gives `qualified_symbol_matches` and never a fuzzy hit
/// (fork #173). Keepers sort before generated stubs, the order otherwise kept.
pub fn find_symbol_matches(project: &dyn ProjectHandle, symbol: &str) -> Vec<Node> {
    let mut nodes = if is_qualified_symbol(symbol) {
        let packages = GoPackageReader::new(project.root());
        let package_of = |path: &str| packages.package_of(path);
        qualified_symbol_matches(&graph_lookup::ProjectLookup(project), symbol, Some(&package_of))
    } else {
        let exact = project.reader().nodes_by_name(symbol);
        if exact.is_empty() {
            return SymbolLookupHost::search_nodes(&graph_lookup::ProjectLookup(project), symbol, 10).into_iter().take(1).collect();
        }
        exact
    };
    let paths: Vec<String> = nodes.iter().map(|n| n.file_path.clone()).collect();
    let is_generated = graph_lookup::generated_files(project.graph(), &paths, |error| project.record_error(error));
    nodes.sort_by_key(|n| is_generated(&n.file_path));
    drop(is_generated);
    nodes
}
