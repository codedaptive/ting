//! Identifier candidates in the fork's pattern priority, excluding its context-specific common-word list.
use crate::context_common_words::CONTEXT_COMMON_WORDS;
use regex::RegexBuilder;
pub fn extract_symbols_from_query(query: &str) -> Result<Vec<String>, regex::Error> {
    let patterns = [
        (r"(?-u:\b)([A-Z][a-z]+(?:[A-Z][a-z]*)*|[a-z]+(?:[A-Z][a-z]*)+)(?-u:\b)", false, 2, false),
        (r"(?-u:\b)([a-z][a-z0-9]*(?:_[a-z0-9]+)+)(?-u:\b)", true, 3, false),
        (r"(?-u:\b)([A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+)(?-u:\b)", false, 1, false),
        (r"(?-u:\b)([A-Z]{2,})(?-u:\b)", false, 1, false),
        (r"(?-u:\b)([a-zA-Z][a-zA-Z0-9]*(?:\.[a-zA-Z][a-zA-Z0-9]*)+)(?-u:\b)", false, 1, true),
        (r"(?-u:\b)([a-z][a-z0-9]{2,})(?-u:\b)", false, 1, false),
    ];
    let mut symbols = Vec::new();
    for (pattern, ignore_case, min, split) in patterns {
        let re = RegexBuilder::new(pattern).case_insensitive(ignore_case).build()?;
        for caps in re.captures_iter(query) {
            let token = &caps[1];
            if token.len() >= min && !symbols.iter().any(|s| s == token) {
                symbols.push(token.into());
            }
            if split {
                for part in token.split('.') {
                    if part.len() >= 2 && !symbols.iter().any(|s| s == part) {
                        symbols.push(part.into());
                    }
                }
            }
        }
    }
    symbols.retain(|s: &String| {
        let lower = s.to_lowercase();
        !CONTEXT_COMMON_WORDS.split_whitespace().any(|word| word == lower)
    });
    Ok(symbols)
}
