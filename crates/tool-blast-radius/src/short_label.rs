//! `short_label`: a name trimmed to fit a report label.

use ::search::search::is_js_whitespace;
use regex::Regex;
use std::sync::LazyLock;

/// Longest label before short_label cuts it.
const MAX_LABEL: usize = 30;

/// JavaScript's `\s`, which the fork's patterns use.
const JS_SPACE: &str =
    r"[\t-\r \u{a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}]";

/// Clause breaks a long name can be cut at without an ellipsis. The words match case-insensitively, ASCII only,
/// as the fork's `/i` does.
static CLAUSE_BREAK: LazyLock<Regex> = LazyLock::new(|| {
    let words = "(?i-u:via|and|for|with|using|in|across|over|from|of|by|to)";
    Regex::new(&format!(
        r"{JS_SPACE}(?:\(|—|-{JS_SPACE})|:{JS_SPACE}|{JS_SPACE}{words}{JS_SPACE}"
    ))
    .unwrap_or_else(|err| panic!("invalid clause break regex: {err}"))
});

/// A leading `concept:` or `concepts:` tag, any case, and the space after it.
static CONCEPT_TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"^(?i-u:concepts?):{JS_SPACE}*"))
        .unwrap_or_else(|err| panic!("invalid concept tag regex: {err}"))
});

/// The fork's `shortLabel` (blast.ts:598-606): `label` without a leading `concept:` tag, trimmed; when longer
/// than MAX_LABEL characters, cut at its first clause break, else at the last word boundary within MAX_LABEL
/// (or at MAX_LABEL when that boundary falls in the first half) with `…` appended.
pub fn short_label(label: &str) -> String {
    let bare = CONCEPT_TAG.replace(label, "");
    let bare = bare.trim_matches(is_js_whitespace);
    let chars: Vec<char> = bare.chars().collect();
    if chars.len() <= MAX_LABEL {
        return bare.to_string();
    }
    let at = CLAUSE_BREAK
        .find(bare)
        .map(|m| bare[..m.start()].chars().count());
    // A break before character 8 would leave a stub, past MAX_LABEL would not fit.
    if let Some(at) = at.filter(|at| (8..=MAX_LABEL).contains(at)) {
        return head(&chars, at);
    }
    let cut = chars[..=MAX_LABEL].iter().rposition(|&c| c == ' ');
    let end = cut.filter(|&cut| cut > MAX_LABEL / 2).unwrap_or(MAX_LABEL);
    format!("{}…", head(&chars, end))
}

/// The first `n` characters of `chars`, without trailing space.
fn head(chars: &[char], n: usize) -> String {
    chars[..n]
        .iter()
        .collect::<String>()
        .trim_end_matches(is_js_whitespace)
        .to_string()
}
