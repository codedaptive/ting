//! Symbol-shaped explore tokens in query order, capped independently of context's lexical terms.
use regex::Regex;
use shared_text::is_js_whitespace;
use search_text::js_length;
pub fn explore_query_tokens(query: &str) -> Result<Vec<String>, String> {
    let ext=Regex::new(r"(?i)\.(?:java|kt|kts|ts|tsx|js|jsx|mjs|cjs|cs|py|go|rb|php|swift|rs|cpp|cc|cxx|c|h|hpp|scala|lua|dart|vue|svelte|astro|erl|hrl)$").map_err(|e|e.to_string())?;
    let symbol =
        Regex::new(r"^[A-Za-z_$][A-Za-z0-9_$]*(?:(?:::|\.)[A-Za-z0-9_$]+)*$").map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for t in query.split(|c: char| is_js_whitespace(c) || matches!(c, ',' | '(' | ')' | '[' | ']')) {
        let token = ext.replace(t, "");
        let token = token.trim_matches(is_js_whitespace);
        if js_length(token) >= 3 && symbol.is_match(token) && !out.iter().any(|s| s == token) {
            out.push(token.to_string());
            if out.len() >= 16 {
                break;
            }
        }
    }
    Ok(out)
}
