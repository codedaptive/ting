//! `rust_bounds_of`: declared generic parameters and their non-marker bounds.

use resolve_rust_tokens::split_rust_top_level;

/// Bounds from item generics and where clauses; `None` means no item declares the parameter.
pub fn rust_bounds_of(name: &str, items: &[(&str, &str)]) -> Option<Vec<String>> {
    let mut declared = false;
    let mut found = Vec::new();
    let mut take = |text: &str| {
        for bound in split_rust_top_level(text, b'+') {
            let b = bound
                .strip_prefix("for")
                .and_then(|s| s.trim_start().strip_prefix('<'))
                .and_then(|s| s.find('>').map(|i| s[i + 1..].trim()))
                .unwrap_or(bound);
            if !b.is_empty() && !b.starts_with(['?', '\'']) {
                found.push(b.to_string());
            }
        }
    };
    for (generics, _) in items {
        for part in split_rust_top_level(generics, b',') {
            let (head, rest) = part.split_once(':').unwrap_or((part, ""));
            if head.split('=').next().unwrap_or(head).trim() == name {
                declared = true;
                take(rest.split('=').next().unwrap_or(rest));
            }
        }
    }
    if !declared {
        return None;
    }
    for (_, clause) in items {
        for part in split_rust_top_level(clause, b',') {
            if let Some((head, rest)) = part.split_once(':') {
                if head.trim() == name {
                    take(rest);
                }
            }
        }
    }
    Some(found)
}
