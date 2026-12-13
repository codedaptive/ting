//! `extract_code_tokens`: the fork's `extractCodeTokens`.

use std::sync::OnceLock;

use regex::Regex;

/// Identifier-shaped tokens in `prompt`, each once, in the order the three passes find them: camelCase /
/// PascalCase-with-inner-cap or snake_case runs, a name directly before `(`, and both sides of an `a.b` member access
/// that is not a doc/data filename. Naming a symbol is a code question in any human language, and these shapes rarely
/// occur in prose. They are candidates only: a brand like `JavaScript` has the shape too, so the hook checks each one
/// against the index. Identifier characters are ASCII, as JavaScript's `\w` is.
pub fn extract_code_tokens(prompt: &str) -> Vec<String> {
    static RUN: OnceLock<Regex> = OnceLock::new();
    static SHAPED: OnceLock<Regex> = OnceLock::new();
    static CALL: OnceLock<Regex> = OnceLock::new();
    static MEMBER: OnceLock<Regex> = OnceLock::new();
    static DOC_DATA_EXT: OnceLock<Regex> = OnceLock::new();
    let run = RUN.get_or_init(|| Regex::new(r"[A-Za-z_$][A-Za-z0-9_$]*").expect("valid regex"));
    // An inner lower-to-upper transition, or an underscore between alphanumerics.
    let shaped = SHAPED.get_or_init(|| Regex::new(r"[a-z][A-Z]|[A-Za-z0-9]_[A-Za-z0-9]").expect("valid regex"));
    // No space before `(`, so prose like "the function (entry point)" does not count.
    let call = CALL.get_or_init(|| Regex::new(r"([A-Za-z_$][A-Za-z0-9_$]*)\(").expect("valid regex"));
    let member = MEMBER.get_or_init(|| {
        Regex::new(r"([A-Za-z_$][A-Za-z0-9_$]*)\.([A-Za-z_$][A-Za-z0-9_$]*)").expect("valid regex")
    });
    // A `name.ext` with one of these extensions is a file reference, not a symbol.
    let doc_data_ext = DOC_DATA_EXT.get_or_init(|| {
        Regex::new(concat!(
            r"(?i)\.(?:md|markdown|txt|rst|json|ya?ml|toml|lock|csv|tsv|log|ini|cfg|conf|env|xml|html?|png|jpe?g",
            r"|gif|svg|pdf)\z",
        ))
        .expect("valid regex")
    });
    let mut out: Vec<String> = Vec::new();
    let mut add = |token: &str| {
        if !out.iter().any(|seen| seen == token) {
            out.push(token.to_string());
        }
    };
    run.find_iter(prompt).map(|m| m.as_str()).filter(|w| shaped.is_match(w)).for_each(&mut add);
    call.captures_iter(prompt).for_each(|c| add(&c[1]));
    for c in member.captures_iter(prompt) {
        if !doc_data_ext.is_match(&c[0]) {
            add(&c[1]);
            add(&c[2]);
        }
    }
    out
}
