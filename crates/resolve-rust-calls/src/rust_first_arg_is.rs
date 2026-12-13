//! `rust_first_arg_is`: source evidence selecting a trait impl's concrete argument.

use resolve_rust_context::rust_lines_of;
use resolve_rust_types::rust_captures;
use resolve_rust_types::rust_name_captures;
use resolve_rust_context::RustCx;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;

/// Whether the call's first argument is a `ty`: written as one, or a name declared or built as one. Unreadable source
/// or no argument list leaves the impl selectable.
pub(crate) fn rust_first_arg_is(ty: &str, r: &UnresolvedRef, cx: RustCx) -> bool {
    let Some(lines) = rust_lines_of(&r.file_path, cx) else {
        return true;
    };
    let line = usize::try_from(r.line).unwrap_or(1).saturating_sub(1);
    let Some(arg) = first_arg(&lines, line, r) else {
        return true;
    };
    if rust_name_captures(ty, &arg, |ty| format!(r"^(?:[A-Za-z_]\w*::)*{ty}\b")).is_some()
    {
        return true;
    }
    if rust_captures(r"^[A-Za-z_]\w*$", &arg).is_none() {
        return false;
    }
    declared_as(&lines, line, &arg, ty)
}

/// The call's first argument as written from the reference over up to five lines, without `&`, `mut`, `*` or a
/// trailing `.clone()`; `None` when the line or the method's argument list is not there.
fn first_arg(lines: &[String], line: usize, r: &UnresolvedRef) -> Option<String> {
    let first = lines.get(line)?;
    let method = r
        .reference_name
        .rsplit([':', '.'])
        .next()
        .unwrap_or_default();
    // Bound lookahead to five lines so a missing call cannot scan the rest of the file.
    let text = std::iter::once(
        first
            .get(rust_byte_column(first, r.column)..)
            .unwrap_or_default(),
    )
    .chain(lines.iter().skip(line + 1).take(4).map(String::as_str))
    .collect::<Vec<_>>()
    .join(" ");
    let open = rust_name_captures(method, &text, |method| format!(r"\b{method}\s*\("))?;
    let start = text.find(&open[0]).unwrap_or(0) + open[0].len();
    let mut depth = 0;
    let end = text
        .as_bytes()
        .iter()
        .enumerate()
        .skip(start)
        .find_map(|(i, c)| {
            match c {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' if depth == 0 => return Some(i),
                b')' | b']' | b'}' => depth -= 1,
                b',' if depth == 0 => return Some(i),
                _ => {}
            }
            None
        })
        .unwrap_or(text.len());
    Some(
        text[start..end]
            .trim()
            .trim_start_matches('&')
            .trim_start()
            .trim_start_matches("mut ")
            .trim_start_matches('*')
            .trim_end_matches(".clone()")
            .to_string(),
    )
}

/// Scan the call's line and preceding lines for a declaration or construction of `arg` as `ty`, stopping at a
/// recognized `fn` header for non-self arguments; `self` may instead answer from the nearest `impl` line.
fn declared_as(lines: &[String], line: usize, arg: &str, ty: &str) -> bool {
    let declared = format!(
        r"\b{}\s*:\s*&?\s*(?:'\w+\s+)?(?:mut\s+)?(?:[A-Za-z_]\w*::)*{}\b",
        regex::escape(arg),
        regex::escape(ty)
    );
    let built = format!(
        r"\blet\s+(?:mut\s+)?{}\s*=\s*&?\s*(?:[A-Za-z_]\w*::)*{}\b",
        regex::escape(arg),
        regex::escape(ty)
    );
    for l in lines.iter().take(line + 1).rev() {
        if arg == "self" && l.trim_start().starts_with("impl") {
            return l.contains(ty);
        }
        if rust_captures(&declared, l).is_some() || rust_captures(&built, l).is_some() {
            return true;
        }
        if arg != "self"
            && rust_captures(
                r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s",
                l,
            )
            .is_some()
        {
            break;
        }
    }
    false
}
