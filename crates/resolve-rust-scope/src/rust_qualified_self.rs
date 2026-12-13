//! `rust_qualified_self`: the qualified self a path ends in.

/// The last segment of a written type, its generics and any `&`, `&'a`, `&mut` or `dyn` before it left out.
fn head(part: &str) -> String {
    let mut s = part.trim();
    loop {
        let before = s;
        if let Some(rest) = s.strip_prefix('&') {
            s = rest.trim_start();
            if let Some(rest) = s.strip_prefix('\'') {
                s = rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_').trim_start();
            }
            if let Some(rest) = s.strip_prefix("mut ") {
                s = rest.trim_start();
            }
        }
        if let Some(rest) = s.strip_prefix("dyn ") {
            s = rest.trim_start();
        }
        if s == before {
            break;
        }
    }
    let path = s.split('<').next().unwrap_or(s).trim();
    let last = path.rsplit("::").next().unwrap_or(path).trim();
    let valid = last.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && last.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
    if valid { last.to_string() } else { String::new() }
}

/// The qualified self the text `before` ends in, written right before `::X` (the fork's `rustQualifiedSelf`): `<T as
/// Trait<A>>::` gives `T` and `Trait`, `<T>::` gives `T` and no trait, each as the last segment of its path without
/// generics. `None` when the text is no qualified self (a turbofish, `Vec::<T>::`, is not one).
pub(crate) fn rust_qualified_self(before: &str) -> Option<(String, Option<String>)> {
    let text = before.trim_end();
    let text = text.strip_suffix("::").unwrap_or(text).trim_end();
    let b = text.as_bytes();
    if !text.ends_with('>') {
        return None;
    }
    let mut depth = 0i32;
    let mut open = None;
    for i in (0..b.len()).rev() {
        if b[i] == b'>' && (i == 0 || b[i - 1] != b'-') {
            depth += 1;
        } else if b[i] == b'<' {
            depth -= 1;
            if depth == 0 {
                open = Some(i);
                break;
            }
        }
    }
    let open = open?;
    if text[..open].trim_end().ends_with("::") {
        return None;
    }
    let inner = text[open + 1..text.len() - 1].trim();
    let split = inner.find(" as ").map(|i| (i, i + 4));
    let self_ty = head(split.map_or(inner, |(i, _)| &inner[..i]));
    let trait_name = split.map(|(_, j)| head(&inner[j..])).filter(|t| !t.is_empty());
    (!self_ty.is_empty()).then_some((self_ty, trait_name))
}
