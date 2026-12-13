//! `last_qualifier_part`: the bare identifier at the end of a qualified query.

use super::scope_text::{scope_parts, without_arity};

/// The last part of `symbol` between scope separators, an arity spelling (`/3`) stripped first; `symbol` itself
/// when nothing is left.
pub fn last_qualifier_part(symbol: &str) -> &str {
    let stripped = without_arity(symbol);
    let no_arity = if stripped.is_empty() {
        symbol
    } else {
        stripped
    };
    scope_parts(no_arity).last().copied().unwrap_or(symbol)
}
