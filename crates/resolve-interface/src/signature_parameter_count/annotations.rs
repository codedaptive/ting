use super::*;

/// `text` with each annotation (`@Named("id")`, `@param:JsonProperty("x")`, `@a.b.C`) and its arguments a space.
pub(super) fn strip_annotations(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    let mut i = 0;
    while i < b.len() {
        let Some(name_end) = (b[i] == b'@').then(|| annotation_name_end(b, i)).flatten() else {
            i += 1;
            continue;
        };
        let open = skip_whitespace(b, name_end);
        let next = if b.get(open) == Some(&b'(') {
            closing_bracket(b, open).map_or(b.len(), |close| close + 1)
        } else {
            name_end
        };
        out.push_str(&text[from..i]);
        out.push(' ');
        from = next;
        i = next;
    }
    out.push_str(&text[from..]);
    out
}

/// Where the annotation name after the `@` at `at` ends: a name, then perhaps a `:` use-site target's name, then
/// `.`-separated names; `None` when no name follows.
fn annotation_name_end(b: &[u8], at: usize) -> Option<usize> {
    let name = |i: usize| {
        b.get(i)
            .filter(|c| c.is_ascii_alphabetic() || matches!(c, b'_' | b'$'))?;
        Some(
            i + b[i..]
                .iter()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$'))
                .count(),
        )
    };
    let after = |end: usize, sep: u8| {
        let at = skip_whitespace(b, end);
        (b.get(at) == Some(&sep))
            .then(|| name(skip_whitespace(b, at + 1)))
            .flatten()
    };
    let mut end = name(skip_whitespace(b, at + 1))?;
    if let Some(target) = after(end, b':') {
        end = target;
    }
    while let Some(next) = after(end, b'.') {
        end = next;
    }
    Some(end)
}

fn skip_whitespace(b: &[u8], mut i: usize) -> usize {
    while b.get(i).is_some_and(u8::is_ascii_whitespace) {
        i += 1;
    }
    i
}
