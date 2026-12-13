use super::*;

/// The argument counts one overload admits, `max` `usize::MAX` for a variadic one, and its parameter-type key.
pub(super) struct Shape {
    pub(super) min: usize,
    pub(super) max: usize,
    pub(super) key: String,
}

/// `text` split at its top-level commas, outside brackets and quotes; `None` when they do not close.
fn top_level_parts(text: &str) -> Option<Vec<&str>> {
    let (mut parts, mut start, mut depth, mut quote, mut escaped) = (Vec::new(), 0, 0i32, None, false);
    for (i, c) in text.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '(' | '<' | '[' | '{' => depth += 1,
            ')' | '>' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    (depth == 0 && quote.is_none()).then(|| {
        parts.push(&text[start..]);
        parts
    })
}

/// A parameter's type as the overload key spells it: its default and its name dropped, whitespace removed.
fn parameter_type(part: &str) -> Option<String> {
    let ty = part.split('=').next().unwrap_or_default().trim();
    let ty = match NAMED_PARAMETER.as_ref()?.captures(ty) {
        Some(c) if !TYPE_WORD.as_ref()?.is_match(&c[2]) && !QUALIFIER_ONLY.as_ref()?.is_match(&c[1]) => {
            c.get(1).map_or(ty, |m| m.as_str())
        }
        _ => ty,
    };
    Some(ty.split_whitespace().collect())
}

/// The shape of a `(params)` signature, `None` when it cannot be read (fork `constructorShape`,
/// cpp-constructor.ts:31-81).
pub(super) fn constructor_shape(signature: Option<&str>) -> Option<Shape> {
    let signature = signature?;
    let text = signature.strip_suffix(';').unwrap_or(signature);
    let text = text.strip_prefix('(')?.strip_suffix(')')?.trim();
    if text.is_empty() || text == "void" {
        return Some(Shape { min: 0, max: 0, key: String::new() });
    }
    let parts = top_level_parts(text)?;
    let comparison = COMPARISON.as_ref()?;
    if parts.iter().any(|p| comparison.is_match(p)) {
        return None;
    }
    let types = parts.iter().map(|p| parameter_type(p)).collect::<Option<Vec<_>>>()?;
    let variadic = parts.iter().any(|p| p.contains("..."));
    Some(Shape {
        key: types.join(","),
        min: parts.iter().filter(|p| !p.contains('=') && !p.contains("...")).count(),
        max: if variadic { usize::MAX } else { parts.len() },
    })
}
