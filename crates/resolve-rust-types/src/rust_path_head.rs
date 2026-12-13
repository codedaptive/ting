//! `rust_path_head`: a type's path, last name and type arguments.

use resolve_rust_tokens::angle_close;

/// `crate::Worker<T>` → (`crate`, `Worker`, `T`); no associated projection or trailing text.
pub fn rust_path_head(text: &str) -> Option<(Vec<String>, String, String)> {
    let mut t = text.trim().trim_start_matches("::").trim_start();
    let mut args = String::new();
    if let Some(open) = t.find('<') {
        if angle_close(t.as_bytes(), open, t.len())? != t.len() - 1 {
            return None;
        }
        args = t[open + 1..t.len() - 1].trim().to_string();
        t = t[..open].trim_end().trim_end_matches("::").trim_end();
    }
    let mut parts: Vec<String> = t.split("::").map(|p| p.trim().to_string()).collect();
    if !parts.iter().all(|p| {
        p.bytes()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
            && p.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
    }) {
        return None;
    }
    Some((
        parts
            .clone()
            .into_iter()
            .take(parts.len().saturating_sub(1))
            .collect(),
        parts.pop()?,
        args,
    ))
}
