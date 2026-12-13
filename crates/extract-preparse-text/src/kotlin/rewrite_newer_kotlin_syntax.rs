//! `rewrite_newer_kotlin_syntax`: the fork's `rewriteNewerKotlinSyntax` (`languages/kotlin.ts`).

use ::source_files::js::index_of;
use ::source_files::js::is_js_space;
use ::source_files::js::is_line_start;
use ::source_files::js::is_word;
use ::source_files::js::js_view;

const SPACE: u16 = b' ' as u16;

/// Kotlin syntax newer than the grammar (tree-sitter-kotlin 0.3.8), rewritten to an older equivalent of the same
/// length so every offset survives; each one otherwise made error recovery drop the class around it:
/// - a `when` guard (Kotlin 2.1), `is H2Dialect if dialect.mode == X ->`, becomes a second condition,
///   `is H2Dialect,   dialect.mode == X ->`, so the guard's references are kept;
/// - an open-ended range (1.9), `1..<n`, becomes `1.. n`;
/// - a multi-dollar string (2.1), `$$"?(@.a == $x)"`, loses its prefix;
/// - a nullable receiver in a function type, `Op<Boolean>?.() -> Op<Boolean>`, becomes `Op<Boolean>.( ) -> …`.
///
/// Each rewrite runs only when its trigger (` if`, `..<`, `$$`, `?.()`) is in the text, as in the fork.
pub fn rewrite_newer_kotlin_syntax(units: &[u16]) -> Vec<u16> {
    let steps: [(&[u8], fn(&[u8], &mut [u16], usize) -> Option<usize>); 4] = [
        (b" if", when_guard),
        (b"..<", open_range),
        (b"$$", multi_dollar_string),
        (b"?.()", nullable_receiver),
    ];
    let mut out = units.to_vec();
    for (trigger, step) in steps {
        let view = js_view(&out);
        if index_of(&view, trigger, 0).is_none() {
            continue;
        }
        let mut at = 0;
        while at < view.len() {
            at = step(&view, &mut out, at).unwrap_or(at + 1);
        }
    }
    out
}

/// The fork's `WHEN_GUARD`, `^([ \t]*!?(?:is|in)[ \t]+(?:(?!->)[^\n])*?[\w>?)\]'"])([ \t]+)if(?=[ \t(])` (`m`):
/// at a line start, rewrite the gap and `if` after the condition's last unit to `,` and spaces, returning the match's
/// end. The condition stops short of `->`, so `is X -> if (…)` (a branch whose body is an if) is left alone. Each part
/// of the pattern reads one way only, so the lazy condition's first end that the rest matches is the match.
fn when_guard(view: &[u8], out: &mut [u16], at: usize) -> Option<usize> {
    if !is_line_start(view, at) {
        return None;
    }
    let mut i = skip_blanks(view, at);
    i += usize::from(view.get(i) == Some(&b'!'));
    if !(view[i..].starts_with(b"is") || view[i..].starts_with(b"in")) {
        return None;
    }
    let mut q = skip_blanks(view, i + 2);
    if q == i + 2 {
        return None;
    }
    loop {
        if let Some(end) = guard_after(view, q) {
            out[q + 1] = u16::from(b',');
            out[q + 2..end].fill(SPACE);
            return Some(end);
        }
        if q >= view.len() || view[q] == b'\n' || view[q..].starts_with(b"->") {
            return None;
        }
        q += 1;
    }
}

/// The end of `[\w>?)\]'"]([ \t]+)if(?=[ \t(])` at `q`, or None when it does not match there.
fn guard_after(view: &[u8], q: usize) -> Option<usize> {
    let last = *view.get(q)?;
    if !(is_word(last) || matches!(last, b'>' | b'?' | b')' | b']' | b'\'' | b'"')) {
        return None;
    }
    let r = skip_blanks(view, q + 1);
    let followed = matches!(view.get(r + 2), Some(b' ' | b'\t' | b'('));
    (r > q + 1 && view[r..].starts_with(b"if") && followed).then_some(r + 2)
}

/// The offset past the run of spaces and tabs at `at`.
fn skip_blanks(view: &[u8], at: usize) -> usize {
    at + view[at..].iter().take_while(|&&b| b == b' ' || b == b'\t').count()
}

/// The fork's `/\.\.</g` → `.. `.
fn open_range(view: &[u8], out: &mut [u16], at: usize) -> Option<usize> {
    if !view[at..].starts_with(b"..<") {
        return None;
    }
    out[at + 2] = SPACE;
    Some(at + 3)
}

/// The fork's `MULTI_DOLLAR_STRING`, `(?<![\w$"])\$\$+(?=")`, blanked to spaces.
fn multi_dollar_string(view: &[u8], out: &mut [u16], at: usize) -> Option<usize> {
    if at > 0 && (is_word(view[at - 1]) || matches!(view[at - 1], b'$' | b'"')) {
        return None;
    }
    let end = at + view[at..].iter().take_while(|&&b| b == b'$').count();
    if end - at < 2 || view.get(end) != Some(&b'"') {
        return None;
    }
    out[at..end].fill(SPACE);
    Some(end)
}

/// The fork's `NULLABLE_RECEIVER_FN`, `([\w>])\?\.\(\)(?=\s*->)`, rewritten to `$1.( )`.
fn nullable_receiver(view: &[u8], out: &mut [u16], at: usize) -> Option<usize> {
    let receiver = *view.get(at)?;
    if !(is_word(receiver) || receiver == b'>') || !view[at + 1..].starts_with(b"?.()") {
        return None;
    }
    let arrow = at + 5 + view[at + 5..].iter().take_while(|&&b| is_js_space(b)).count();
    if !view[arrow..].starts_with(b"->") {
        return None;
    }
    for (unit, b) in out[at + 1..at + 5].iter_mut().zip(b".( )") {
        *unit = u16::from(*b);
    }
    Some(at + 5)
}
