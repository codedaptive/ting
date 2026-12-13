//! Exact-symbol misses with distinct fuzzy suggestions, saying the index is what was searched
//! (SPEC-ting-server rule 47).

/// `Symbol "<symbol>" not found in the index`, suggesting at most three other names in search order.
pub(crate) fn format_symbol_not_found(symbol: &str, fuzzy_names: &[String]) -> String {
    let mut suggestions = Vec::new();
    for name in fuzzy_names {
        if name != symbol && !suggestions.contains(&name.as_str()) {
            suggestions.push(name.as_str());
        }
        if suggestions.len() == 3 {
            break;
        }
    }
    if suggestions.is_empty() {
        return format!("Symbol \"{symbol}\" not found in the index");
    }
    format!(
        "Symbol \"{symbol}\" not found in the index — did you mean: {}?",
        suggestions.join(", ")
    )
}
