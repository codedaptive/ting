//! The href a navigation call reaches through a local variable (fork frameworks/expo-router.ts:467-513).

use crate::balanced::balanced;
use crate::max_call_lines::MAX_CALL_LINES;
use crate::nth_argument_text::nth_argument_text;
use crate::parse_href_expression::parse_href_expression;
use crate::strip_cast_tail::strip_cast_tail;
use crate::href_literal::HrefLiteral;
use ::resolve_base_cache::cached_regex::cached_regex;
use regex::Regex;

/// When the call's first argument is a bare identifier, the href of its nearest `const`/`let`/`var` initializer
/// above the call, searching up to 1-based line `enclosing_start`. The initializer is the rest of the declaring line
/// plus the lines that continue it (:503-509). A reassignment met before the declaration, an initializer that is not
/// static, or no declaration gives `None`.
pub fn read_href_via_local<S: AsRef<str>>(
    lines: &[S],
    line: u32,
    column: u32,
    method: &str,
    enclosing_start: u32,
) -> Option<HrefLiteral> {
    let arg = nth_argument_text(lines, line, column, method, 0)?;
    let ident = strip_cast_tail(arg.trim());
    if !is_identifier(ident) {
        return None;
    }
    let name = regex::escape(ident);
    // :492-493; the fork's `=(?!=)` lookahead is checked by `assignment_end`, and its ASCII `\w` is spelled out.
    let decl = cached_regex(&format!(r"\b(?:const|let|var)\s+{name}\s*(?::[^=]*?)?="))?;
    let reassign = cached_regex(&format!(r"(?:^|[^.0-9A-Za-z_$]){name}\s*="))?;
    let call = (line as usize).checked_sub(1)?;
    let from = (enclosing_start as usize).saturating_sub(1);
    for i in (from..call).rev() {
        let Some(text) = lines.get(i).map(AsRef::as_ref) else {
            continue;
        };
        let Some(end) = assignment_end(&decl, text) else {
            if assignment_end(&reassign, text).is_some() {
                return None;
            }
            continue;
        };
        let mut init = text[end..].to_string();
        for next in lines.iter().take(call.min(i + MAX_CALL_LINES)).skip(i + 1) {
            let next = next.as_ref();
            if !is_continuation(next.trim_start()) && balanced(&init) {
                break;
            }
            init.push('\n');
            init.push_str(next);
        }
        return parse_href_expression(&init);
    }
    None
}

/// expo-router.ts:491: `[A-Za-z_$][\w$]*` with ASCII `\w`.
fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// expo-router.ts:468 (`CONTINUATION`): a line that continues the previous statement.
fn is_continuation(s: &str) -> bool {
    s.starts_with(['?', ':', '.', ')', ']', '}', '`', '\'', '"', '+', '&', '|'])
}

/// End of the first match of `re` in `text` not followed by `=`, so `==` and `===` are comparisons.
fn assignment_end(re: &Regex, text: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(m) = re.find_at(text, from) {
        if !text[m.end()..].starts_with('=') {
            return Some(m.end());
        }
        from = m.start() + text[m.start()..].chars().next().map_or(1, char::len_utf8);
    }
    None
}
