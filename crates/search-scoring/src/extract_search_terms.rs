//! `extract_search_terms`: the fork's `extractSearchTerms` (query-utils.ts:156-215).

use std::sync::OnceLock;

use regex::Regex;

use super::split_camel_humps::split_camel_humps;
use crate::is_stop_word;
use crate::stem_variants;

/// The search terms of `query`, lowercased and deduplicated, in this order:
/// 1. whole camelCase/PascalCase compounds (`scrapeLoop`, `UserService`), 3+ characters;
/// 2. whole snake_case compounds (`scrape_loop`), 3+ characters;
/// 3. the words after splitting camel humps, acronym runs (`HTMLParser` → HTML Parser), `_`, `.` and any other
///    non-alphanumeric, each 3+ characters and not a stop word;
/// 4. with `stems`, the `stem_variants` of every term so far that are neither terms nor stop words.
///
/// Word boundaries and letters are ASCII, as in the fork's regexes.
pub fn extract_search_terms(query: &str, stems: bool) -> Vec<String> {
    static COMPOUND: OnceLock<Regex> = OnceLock::new();
    static SNAKE: OnceLock<Regex> = OnceLock::new();
    static ACRONYM: OnceLock<Regex> = OnceLock::new();
    let compound = COMPOUND.get_or_init(|| {
        Regex::new(
            r"(?-u:\b)([a-zA-Z][a-zA-Z0-9]*(?:[A-Z][a-z]+)+|[A-Z][a-z]+(?:[A-Z][a-z]*)+)(?-u:\b)",
        )
        .expect("valid regex")
    });
    let snake = SNAKE.get_or_init(|| {
        Regex::new(r"(?-u:\b)([a-zA-Z][a-zA-Z0-9]*(?:_[a-zA-Z0-9]+)+)(?-u:\b)")
            .expect("valid regex")
    });
    let acronym = ACRONYM.get_or_init(|| Regex::new(r"([A-Z]+)([A-Z][a-z])").expect("valid regex"));

    let mut tokens: Vec<String> = Vec::new();
    let add = |tokens: &mut Vec<String>, t: String| {
        if !tokens.contains(&t) {
            tokens.push(t);
        }
    };
    for pattern in [compound, snake] {
        for m in pattern.captures_iter(query) {
            let whole = &m[1];
            if whole.len() >= 3 {
                add(&mut tokens, whole.to_lowercase());
            }
        }
    }
    let camel_split = split_camel_humps(query);
    let camel_split = acronym.replace_all(&camel_split, "${1} ${2}");
    for word in camel_split.split(|c: char| !c.is_ascii_alphanumeric()) {
        let lower = word.to_lowercase();
        if lower.len() < 3 || is_stop_word(&lower) {
            continue;
        }
        add(&mut tokens, lower);
    }
    if stems {
        let mut extra: Vec<String> = Vec::new();
        for token in &tokens {
            for variant in stem_variants(token) {
                if !tokens.contains(&variant)
                    && !is_stop_word(&variant)
                    && !extra.contains(&variant)
                {
                    extra.push(variant);
                }
            }
        }
        tokens.extend(extra);
    }
    tokens
}
