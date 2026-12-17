//! `name_match_bonus`: the fork's `nameMatchBonus` (query-utils.ts:438-477).

use super::split_camel_humps::split_camel_humps;
use shared_text::is_js_whitespace;
use search_text::js_length;

/// The bonus for how `node_name` matches `query`, the first arm that fires:
/// - 80: the name equals the query with its whitespace removed (both lowercased);
/// - 60: the query has two or more whitespace tokens (of 2+ characters) and one equals the name;
/// - `round(10 + 30 · |query| / |name|)`: the name starts with the whitespace-free query (below 40 unless equal);
/// - 15: the query splits (camelCase humps, whitespace, `_ . -`) into two or more terms of 2+ characters, all in
///   the name;
/// - 10: the name contains the whitespace-free query;
/// - 0 otherwise.
///
/// Lengths are UTF-16 units, as the fork's.
pub fn name_match_bonus(node_name: &str, query: &str) -> i32 {
    let name_lower = node_name.to_lowercase();
    let raw_terms: Vec<String> = split_camel_humps(query)
        .split(|c: char| is_js_whitespace(c) || matches!(c, '_' | '.' | '-'))
        .map(str::to_lowercase)
        .filter(|t| js_length(t) >= 2)
        .collect();
    let query_tokens: Vec<String> = query
        .split(is_js_whitespace)
        .map(str::to_lowercase)
        .filter(|t| js_length(t) >= 2)
        .collect();
    let query_lower: String = query
        .chars()
        .filter(|c| !is_js_whitespace(*c))
        .collect::<String>()
        .to_lowercase();

    if name_lower == query_lower {
        return 80;
    }
    if query_tokens.len() > 1 && query_tokens.contains(&name_lower) {
        return 60;
    }
    if name_lower.starts_with(&query_lower) {
        let ratio = js_length(&query_lower) as f64 / js_length(&name_lower) as f64;
        // Math.round; the value is positive, where it and f64::round agree.
        return (10.0 + 30.0 * ratio).round() as i32;
    }
    if raw_terms.len() > 1 && raw_terms.iter().all(|t| name_lower.contains(t.as_str())) {
        return 15;
    }
    if name_lower.contains(&query_lower) {
        return 10;
    }
    0
}
