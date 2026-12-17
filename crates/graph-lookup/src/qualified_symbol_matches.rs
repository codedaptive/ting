//! `qualified_symbol_matches`: the nodes a qualified query names, in search-rank order.

use ::shared_model::Node;

use super::last_qualifier_part::last_qualifier_part;
use super::matches_symbol::matches_symbol;
use super::symbol_lookup_host::SymbolLookupHost;

/// The search's top 50 hits for `symbol` that satisfy the matcher (the bare last part is searched instead when
/// the whole query finds nothing, since the search strips colons); when none does, every exact-name definition
/// of the last part that does. The search ranks and truncates, so a definition can sit below its cut; the
/// exact-name index is complete.
pub fn qualified_symbol_matches(
    host: &dyn SymbolLookupHost,
    symbol: &str,
    go_package_of: Option<&dyn Fn(&str) -> Option<String>>,
) -> Vec<Node> {
    let tail = last_qualifier_part(symbol);
    let mut hits = host.search_nodes(symbol, 50);
    if hits.is_empty() && !tail.is_empty() && tail != symbol {
        hits = host.search_nodes(tail, 50);
    }
    let ranked: Vec<Node> = hits
        .into_iter()
        .filter(|n| matches_symbol(n, symbol, go_package_of))
        .collect();
    if !ranked.is_empty() || tail.is_empty() {
        return ranked;
    }
    host.nodes_by_name(tail)
        .into_iter()
        .filter(|n| matches_symbol(n, symbol, go_package_of))
        .collect()
}
