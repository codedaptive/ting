//! `is_qualified_symbol`: whether a query carries a scope qualifier.

/// Whether `symbol` has a `.`, a `/` or a `::` in it.
pub fn is_qualified_symbol(symbol: &str) -> bool {
    symbol.contains(['.', '/']) || symbol.contains("::")
}
