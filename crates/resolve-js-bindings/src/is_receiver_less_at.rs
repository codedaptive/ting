//! `is_receiver_less_at`: whether a call written at a place on its line has no receiver.

use crate::opens_call::opens_call;
use resolve_javascript::is_js_family;
use ::resolve_base::source_text::is_js_word_char;
use ::shared::Language;

/// Keywords after which a name starts an expression, so a call there has no receiver (fork `BARE_CALL_KEYWORDS`,
/// `name-matcher.ts:4582-4585`).
const BARE_CALL_KEYWORDS: [&str; 19] = [
    "return", "await", "yield", "typeof", "void", "new", "else", "case", "throw", "in", "of", "instanceof", "go",
    "defer", "if", "switch", "for", "range", "do",
];

/// The fork's `\w`: JavaScript's is ASCII-only.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Fork `JS_PEELED_CALLEE_TAIL` (`name-matcher.ts:4573`), sticky at the end of the name: a wrapper the extractor sees
/// through, `fn!()`, `(fn)()`, `(fn as F)()`, `(fn satisfies F)()`.
fn peeled_callee_tail(rest: &str) -> bool {
    let trimmed = rest.trim_start();
    if trimmed.starts_with(['!', ')']) {
        return true;
    }
    trimmed.len() < rest.len()
        && ["as", "satisfies"].iter().any(|keyword| {
            trimmed
                .strip_prefix(keyword)
                .is_some_and(|tail| !tail.starts_with(is_js_word_char))
        })
}

/// Whether a call to `name` written at byte `at` of `line`, in `language`, has no receiver (fork `isReceiverLessCall`,
/// `name-matcher.ts:4545-4564`, once the line is read): `relogin(ctx)`, `return describe('x')`, not `l.relogin(ctx)`.
/// The name must be at `at` and followed by a call opener (in the JS family, also by a wrapper's tail), and preceded
/// by nothing, whitespace, an operator or an opener, or one of `BARE_CALL_KEYWORDS`; in the JS family a `)` before it
/// closes a statement header (`if (open) setOpen()`).
pub fn is_receiver_less_at(line: &str, at: usize, name: &str, language: Language) -> bool {
    let js = is_js_family(language);
    let Some(rest) = line[at..].strip_prefix(name) else {
        return false;
    };
    if !opens_call(rest) && !(js && peeled_callee_tail(rest)) {
        return false;
    }
    let before = line[..at].trim_end();
    let Some(last) = before.chars().next_back() else {
        return true;
    };
    if !(is_word(last) || matches!(last, '.' | '$' | ']' | ')')) || (last == ')' && js) {
        return true;
    }
    BARE_CALL_KEYWORDS.contains(&&before[before.trim_end_matches(is_word).len()..])
}
