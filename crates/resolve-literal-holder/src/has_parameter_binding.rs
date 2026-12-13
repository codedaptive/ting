//! `has_parameter_binding`: whether code takes a name as a parameter (fork name-matcher.ts:31721).

use ::resolve_base::source_text::is_js_word_char;

/// Whether `name` stands at `at` in `text` as a whole word: no `[\w$]` on either side.
fn is_word_at(text: &str, at: usize, name: &str) -> bool {
    !text[..at].ends_with(is_js_word_char) && !text[at + name.len()..].starts_with(is_js_word_char)
}

/// Whether the text before a `(` ends with a control-flow word, `if`, `while`, `for`, `switch` or `with`, on a word
/// boundary (fork name-matcher.ts:31725, `\b(?:if|while|for|switch|with)\s*$`).
fn ends_with_control_word(before: &str) -> bool {
    let before = before.trim_end();
    ["if", "while", "for", "switch", "with"].iter().any(|word| {
        before
            .strip_suffix(word)
            .is_some_and(|rest| !rest.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
    })
}

/// Whether a parameter list's close is followed by a body: `=>` or `{`, after an optional `: Type` (fork
/// name-matcher.ts:31732, `^\s*(?::[^=;{]*)?(?:=>|\{)`).
fn opens_body(after: &str) -> bool {
    let rest = after.trim_start();
    let rest = rest.strip_prefix(':').map_or(rest, |typed| &typed[typed.find(['=', ';', '{']).unwrap_or(typed.len())..]);
    rest.starts_with("=>") || rest.starts_with('{')
}

/// Whether `code` takes `name` as a parameter (fork `hasParameterBinding`, name-matcher.ts:31721-31735): a bare
/// `name =>`, or a balanced `(…)` that is no control-flow head's, names `name` as a whole word, and opens a body.
pub(crate) fn has_parameter_binding(code: &str, name: &str) -> bool {
    let arrow = code.match_indices(name).any(|(at, _)| {
        !code[..at].ends_with(is_js_word_char) && code[at + name.len()..].trim_start().starts_with("=>")
    });
    if arrow {
        return true;
    }
    let bytes = code.as_bytes();
    (0..bytes.len()).filter(|&i| bytes[i] == b'(').any(|i| {
        if ends_with_control_word(&code[..i]) {
            return false;
        }
        let mut depth = 1;
        let mut j = i + 1;
        while j < bytes.len() && depth > 0 {
            match bytes[j] {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            j += 1;
        }
        if depth != 0 {
            return false;
        }
        let list = &code[i + 1..j - 1];
        list.match_indices(name).any(|(at, _)| is_word_at(list, at, name)) && opens_body(&code[j..])
    })
}
