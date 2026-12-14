//! `find_all_symbols`: every definition a callers, callees or impact symbol names.

use std::collections::HashSet;

use graph::graph::go_package::GoPackageReader;
use graph::graph::symbol_lookup::{is_qualified_symbol, qualified_symbol_matches, SymbolLookupHost};
use tool_protocol::ProjectHandle;
use shared::{Language, Node};

use crate::symbol_matches::SymbolMatches;

/// How many near names a did-you-mean hint offers, from the search's top five hits.
const SUGGESTIONS: usize = 3;

/// The fork's `findAllSymbols` (named-symbol-flow.ts). A dotted lowercase Nix option path resolves by the Nix
/// convention first: the `options.<path>` declaration, the exact write, then up to 12 longer writes; at most 10,
/// Nix nodes only. Failed prefix reads are retained in the graph's error slot for the handler to report.
/// Otherwise exact matches only (fork #1473): a bare name reads the exact-name index, a qualified one
/// `qualified_symbol_matches` (Go package qualifiers read from the file). No match is never the top fuzzy hit: the
/// search's near names (up to three, not the name itself) go in a did-you-mean note. Several matches sort keepers
/// before generated stubs and carry the aggregation note listing each one's kind and place.
pub fn find_all_symbols(project: &dyn ProjectHandle, symbol: &str) -> SymbolMatches {
    if is_nix_option_path(symbol) {
        let store = project.graph();
        let mut hits = project.reader().nodes_by_name(&format!("options.{symbol}"));
        hits.extend(project.reader().nodes_by_name(symbol));
        match store.nodes_by_name_prefix(&format!("{symbol}."), 12) {
            Ok(prefixes) => hits.extend(prefixes),
            Err(error) => project.record_error(error),
        }
        let mut seen = HashSet::new();
        let nodes: Vec<Node> = hits
            .into_iter()
            .filter(|n| n.language == Language::Nix && seen.insert(n.id.clone()))
            .take(10)
            .collect();
        if !nodes.is_empty() {
            return SymbolMatches { nodes, note: String::new() };
        }
    }
    let mut nodes = if is_qualified_symbol(symbol) {
        let packages = GoPackageReader::new(project.root());
        let package_of = |path: &str| packages.package_of(path);
        qualified_symbol_matches(&graph_lookup::ProjectLookup(project), symbol, Some(&package_of))
    } else {
        project.reader().nodes_by_name(symbol)
    };
    if nodes.is_empty() {
        let mut names: Vec<String> = Vec::new();
        for hit in SymbolLookupHost::search_nodes(&graph_lookup::ProjectLookup(project), symbol, 5) {
            if hit.name != symbol && !names.contains(&hit.name) {
                names.push(hit.name);
            }
        }
        names.truncate(SUGGESTIONS);
        let note = if names.is_empty() {
            String::new()
        } else {
            format!("\n\n> **Note:** no symbol named \"{symbol}\". Did you mean: {}?", names.join(", "))
        };
        return SymbolMatches { nodes, note };
    }
    if nodes.len() == 1 {
        return SymbolMatches { nodes, note: String::new() };
    }
    let paths: Vec<String> = nodes.iter().map(|n| n.file_path.clone()).collect();
    let is_generated = graph_lookup::generated_files(project.graph(), &paths, |error| project.record_error(error));
    nodes.sort_by_key(|n| is_generated(&n.file_path));
    drop(is_generated);
    let places: Vec<String> =
        nodes.iter().map(|n| format!("{} at {}:{}", n.kind, n.file_path, n.start_line)).collect();
    let note = format!(
        "\n\n> **Note:** Aggregated results across {} symbols named \"{symbol}\": {}",
        nodes.len(),
        places.join(", ")
    );
    SymbolMatches { nodes, note }
}

/// The fork's `/^[a-z][\w'-]*(?:\.[\w'-]+)+$/`: a lowercase ASCII letter, then two or more dot-separated non-empty
/// segments of ASCII word characters, `'` and `-`.
fn is_nix_option_path(symbol: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '\'' || c == '-';
    let mut segments = symbol.split('.');
    let first = segments.next().unwrap_or("");
    let rest: Vec<&str> = segments.collect();
    first.starts_with(|c: char| c.is_ascii_lowercase())
        && first.chars().all(word)
        && !rest.is_empty()
        && rest.iter().all(|s| !s.is_empty() && s.chars().all(word))
}
