//! `cpp_implicit_receiver`: how a C++ call recorded by its bare name is written.

use resolve_base_model::context::{file_lines, ResolutionContext};
use resolve_base_model::types::UnresolvedRef;

/// The length of the `this->` or `(*this).` receiver, with any `template` after it, that `text` starts with; 0 when
/// it has none (fork `CPP_THIS_RECEIVER`, name-matcher.ts:18768).
fn this_receiver_len(text: &str) -> usize {
    let after = text
        .strip_prefix("this")
        .and_then(|t| t.trim_start().strip_prefix("->"))
        .or_else(|| {
            let t = text.strip_prefix('(')?.trim_start().strip_prefix('*')?;
            let t = t.trim_start().strip_prefix("this")?.trim_start().strip_prefix(')')?;
            t.trim_start().strip_prefix('.')
        });
    let Some(after) = after else { return 0 };
    let after = after.trim_start();
    let after = match after.strip_prefix("template") {
        Some(t) if t.starts_with(char::is_whitespace) => t.trim_start(),
        _ => after,
    };
    text.len() - after.len()
}

/// Whether `c` continues an identifier (JavaScript's `[\w$]`).
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

/// Whether `before` (trimmed) ends with `this->` or `(*this).`, not as the tail of a longer name.
fn ends_on_this(before: &str) -> bool {
    let head = before
        .strip_suffix("->")
        .and_then(|b| b.trim_end().strip_suffix("this"))
        .or_else(|| {
            let b = before.strip_suffix('.')?.trim_end().strip_suffix(')')?;
            let b = b.trim_end().strip_suffix("this")?.trim_end().strip_suffix('*')?;
            b.trim_end().strip_suffix('(')
        });
    head.is_some_and(|h| !h.ends_with(is_word))
}

/// Whether `text` from byte `from` on is an argument list, after any template arguments (`<Foo, 3>(`) (fork
/// `cppArgumentListFollows`, name-matcher.ts:18973-18989).
fn argument_list_follows(text: &str, from: usize) -> bool {
    let bytes = text.as_bytes();
    let skip = |mut i: usize| {
        while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        i
    };
    let mut i = skip(from);
    if bytes.get(i) == Some(&b'<') {
        let mut depth = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'<' => depth += 1,
                b'>' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                b';' | b'{' | b'}' => return false,
                _ => {}
            }
            i += 1;
        }
        if depth != 0 {
            return false;
        }
        i = skip(i + 1);
    }
    bytes.get(i) == Some(&b'(')
}

/// The byte index of the UTF-16 code unit `column` of `line`, as the fork slices it; `None` past the line's end or
/// inside a character.
fn utf16_index(line: &str, column: usize) -> Option<usize> {
    let mut units = 0;
    for (index, c) in line.char_indices() {
        if units >= column {
            return (units == column).then_some(index);
        }
        units += c.len_utf16();
    }
    (units == column).then_some(line.len())
}

/// Where in `line` a call's `column` is when it counts UTF-8 bytes: `Some(column)` when a character starts there and
/// wider characters before it make that differ from the UTF-16 reading (fork `cppUtf8Column`,
/// name-matcher.ts:18803-18812).
fn utf8_column(line: &str, column: usize) -> Option<usize> {
    (line.is_char_boundary(column) && !line[..column].is_ascii()).then_some(column)
}

/// The verdict for the call `name` read at byte `index` of `line`.
fn written_at(line: &str, index: usize, name: &str) -> Option<&'static str> {
    let text = &line[index..];
    let own = this_receiver_len(text);
    let before = line[..index].trim_end();
    let on_this = own > 0 || ends_on_this(before);
    if !on_this && (before.ends_with('.') || before.ends_with("->") || before.ends_with("::")) {
        return None;
    }
    let rest = text[own..].strip_prefix(name)?;
    if rest.starts_with(is_word) {
        return None;
    }
    let from = text.len() - own - rest.len();
    argument_list_follows(&text[own..], from).then_some(if on_this { "this" } else { "bare" })
}

/// How the C++ call recorded by its bare name `r.reference_name` is written at its column: `Some("bare")` with no
/// receiver, `Some("this")` on `this->` or `(*this).` (a `template` may follow), `None` for anything else: another
/// object's call, or a name no argument list follows. The column is read as UTF-16 code units first and, on a line
/// with wider characters, as UTF-8 bytes next (fork `cppImplicitReceiver`, name-matcher.ts:18778-18801).
pub(crate) fn cpp_implicit_receiver(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<&'static str> {
    let lines = file_lines(ctx, &r.file_path)?;
    let line = lines.get((r.line as usize).checked_sub(1)?)?;
    let column = r.column as usize;
    let verdict = utf16_index(line, column).and_then(|i| written_at(line, i, &r.reference_name));
    if verdict.is_some() || line.is_ascii() {
        return verdict;
    }
    written_at(line, utf8_column(line, column)?, &r.reference_name)
}
