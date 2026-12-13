//! `query_symbol_tokens`: the fork's `querySymbolTokens` and `isPreciseSymbolToken` (query-paths.ts).

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;

use search_text::js_length;

/// Symbol tokens consulted per query: explore's named-symbol seeder's cap.
const MAX_SYMBOL_TOKENS: usize = 16;

/// The precise symbol tokens a query names, as explore's seeder reads them, at most 16, deduplicated: each token
/// split on `, ( ) [ ] { }` (so `clampedInt()` counts), stripped of leading quotes/backticks/`<` and trailing
/// quotes/backticks/`>`/punctuation, kept when 3+ characters, shaped like a symbol (`clampedInt`,
/// `SQLCompiler.as_sql`, `Engine::ServeHTTP`), unmistakably code (a `.`, `_`, `$` or `::`, a camel hump, or a
/// leading capital: a bare lowercase word is English too) and not the basename of an indexed file.
pub(super) fn query_symbol_tokens(
    tokens: &[&str],
    indexed_basenames: &HashSet<String>,
) -> Vec<String> {
    static SYMBOL: OnceLock<Regex> = OnceLock::new();
    static HUMP: OnceLock<Regex> = OnceLock::new();
    let symbol = SYMBOL.get_or_init(|| {
        Regex::new(r"^[A-Za-z_$][A-Za-z0-9_$]*(?:(?:::|\.)[A-Za-z0-9_$]+)*$").expect("valid regex")
    });
    let hump = HUMP.get_or_init(|| Regex::new(r"[a-z][A-Z]").expect("valid regex"));
    let mut out: Vec<String> = Vec::new();
    for raw in tokens {
        for part in raw.split([',', '(', ')', '[', ']', '{', '}']) {
            let t = part
                .trim_start_matches(['\'', '"', '`', '<'])
                .trim_end_matches(['\'', '"', '`', '>', '.', ',', ';', ':', '!', '?']);
            let precise = t.contains(['.', '_', '$'])
                || t.contains("::")
                || hump.is_match(t)
                || t.starts_with(|c: char| c.is_ascii_uppercase());
            if js_length(t) < 3 || !symbol.is_match(t) || !precise {
                continue;
            }
            if indexed_basenames.contains(&t.to_lowercase()) {
                continue;
            }
            if !out.iter().any(|o| o == t) {
                out.push(t.to_string());
            }
            if out.len() >= MAX_SYMBOL_TOKENS {
                return out;
            }
        }
    }
    out
}
