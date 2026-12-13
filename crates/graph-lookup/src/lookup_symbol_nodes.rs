//! `lookup_symbol_nodes`: the one path from a symbol name a person typed to the definitions it names.

use super::group_definitions::group_definitions;
use super::is_qualified_symbol::is_qualified_symbol;
use super::last_qualifier_part::last_qualifier_part;
use super::matches_symbol::matches_symbol;
use super::symbol_lookup_host::SymbolLookupHost;
use super::symbol_lookup_result::SymbolLookupResult;

/// The definitions `symbol` names. The exact-name index is read first and is authoritative (complete and
/// uncapped, where the search ranks, truncates and drops `::`), filtered by the qualifier written; only when it
/// gives nothing are the search's top 50 hits tried, and they too must satisfy the matcher, so a partial or
/// mistyped name resolves to nothing rather than to the top fuzzy hit (fork #1473). Keepers sort before
/// generated stubs, the order otherwise kept.
pub fn lookup_symbol_nodes(
    host: &dyn SymbolLookupHost,
    symbol: &str,
    go_package_of: Option<&dyn Fn(&str) -> Option<String>>,
) -> SymbolLookupResult {
    let qualified = is_qualified_symbol(symbol);
    let tail = if qualified {
        last_qualifier_part(symbol)
    } else {
        symbol
    };
    let mut nodes = if tail.is_empty() {
        Vec::new()
    } else {
        host.nodes_by_name(tail)
    };
    if qualified {
        nodes.retain(|n| matches_symbol(n, symbol, go_package_of));
    }
    if nodes.is_empty() {
        nodes = host
            .search_nodes(symbol, 50)
            .into_iter()
            .filter(|n| matches_symbol(n, symbol, go_package_of))
            .collect();
    }
    if nodes.is_empty() {
        return SymbolLookupResult {
            nodes,
            ambiguous: false,
        };
    }
    let paths: Vec<String> = nodes.iter().map(|n| n.file_path.clone()).collect();
    let is_generated = host.generated_file_predicate(&paths);
    nodes.sort_by_key(|n| is_generated(&n.file_path));
    let ambiguous = group_definitions(&nodes, None).groups.len() > 1;
    SymbolLookupResult { nodes, ambiguous }
}
