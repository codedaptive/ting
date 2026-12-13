//! `rust_line_path`: the path a line writes a bare name through.

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The identifier `text` ends in, as its start, when one does.
fn trailing_ident(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    let mut s = b.len();
    while s > 0 && is_word(b[s - 1]) {
        s -= 1;
    }
    while s < b.len() && !(b[s].is_ascii_alphabetic() || b[s] == b'_') {
        s += 1;
    }
    (s < b.len()).then_some(s)
}

/// `text` without a trailing `\s*::\s*`, when it has one.
fn strip_sep(text: &str) -> Option<&str> {
    Some(text.trim_end().strip_suffix("::")?.trim_end())
}

/// The path `before` ends in, read back from its end as `((?:ident\s*::\s*)*)(ident)?\s*::\s*$` would match it: the
/// segments before the last one, the last one (`None` when the path is a bare `::`), and the offset the path starts at.
fn trailing_path(before: &str, last_required: bool) -> Option<(Vec<String>, Option<String>, usize)> {
    // Every `rest` is a prefix of `before`, so its length is an offset in `before`.
    let mut rest = strip_sep(before)?;
    let mut start = rest.len();
    let last = trailing_ident(rest).map(|s| {
        let id = rest[s..].to_string();
        rest = &rest[..s];
        start = s;
        id
    });
    if last.is_none() && last_required {
        return None;
    }
    let mut segments = Vec::new();
    while let Some(inner) = strip_sep(rest) {
        let Some(s) = trailing_ident(inner) else { break };
        segments.push(inner[s..].to_string());
        rest = &inner[..s];
        start = s;
    }
    segments.reverse();
    Some((segments, last, start))
}

/// Whether `name` stands at `q` of `line` as a word, with no word character after it.
fn ends_word(line: &str, q: usize, name: &str) -> bool {
    line[q..].starts_with(name) && line.as_bytes().get(q + name.len()).is_none_or(|&c| !is_word(c))
}

/// The path `line` writes the bare `name` through, as the fork's `isRustNameInScope` reads it: as `(prefix segments,
/// last segment)` (`crate::error::Result` → `(["crate"], "error")`; `<T as Tr>::Err` → `([], "")`). Read before the
/// reference's `column` when the name stands there after a `::`; else, when every mention of the name on the line
/// follows a word character, `$` or `:`, the path before its first mention written through one (the reference's
/// column may point elsewhere). `None` when the name is written bare.
pub(crate) fn rust_line_path(line: &str, column: usize, name: &str) -> Option<(Vec<String>, String)> {
    let before = line.get(..column)?;
    if line[column..].starts_with(name) && before.trim_end().ends_with("::") {
        let (segments, last, _) = trailing_path(before, false)?;
        return Some((segments, last.unwrap_or_default()));
    }
    let b = line.as_bytes();
    let mentions: Vec<usize> = line.match_indices(name).map(|(q, _)| q).filter(|&q| ends_word(line, q, name)).collect();
    if mentions.iter().any(|&q| q == 0 || !(is_word(b[q - 1]) || b[q - 1] == b'$' || b[q - 1] == b':')) {
        return None;
    }
    let best = mentions
        .iter()
        .filter_map(|&q| trailing_path(&line[..q], true).map(|(segments, last, start)| (start, q, segments, last)))
        .min_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))?;
    Some((best.2, best.3.unwrap_or_default()))
}
