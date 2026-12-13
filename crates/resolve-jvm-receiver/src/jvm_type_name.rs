//! `jvm_type_name`: a Java type as a declaration writes it, spelled for lookup.

use resolve_base_cache::cached_regex::cached_regex;

/// The capitalized words a type position can hold without naming a type (the capitalized part of the fork's
/// `NON_TYPE_RECEIVER_TOKENS`; its lowercase words never form a class chain, which starts capitalized).
const NON_TYPE_CHAINS: [&str; 3] = ["None", "True", "False"];

/// A Java type expression as a lookup name (fork `javaTypeName`, `name-matcher.ts:21429-21443`): `<...>` groups
/// dropped (innermost first, until none is left), then `[]`, a trailing `...` and whitespace; the trailing capitalized
/// `.` segments are the class chain, joined by `::` (`Map.Entry<K, V>` is `Map::Entry`), and a package written before
/// it stays in front, dotted (`org.app.Message`). `None` for a primitive or anything else with no capitalized tail.
pub(crate) fn jvm_type_name(raw: &str) -> Option<String> {
    let group = cached_regex(r"<[^<>]*>")?;
    let mut text = raw.to_owned();
    loop {
        let next = group.replace_all(&text, "").into_owned();
        if next == text {
            break;
        }
        text = next;
    }
    let text = cached_regex(r"\[\s*\]")?.replace_all(&text, "");
    let text: String = text
        .strip_suffix("...")
        .unwrap_or(&text)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let segments: Vec<&str> = text.split('.').filter(|s| !s.is_empty()).collect();
    let first = segments
        .iter()
        .rposition(|s| !is_class_segment(s))
        .map_or(0, |i| i + 1);
    let chain = segments[first..].join("::");
    if chain.is_empty() || NON_TYPE_CHAINS.contains(&chain.as_str()) {
        return None;
    }
    Some(match first {
        0 => chain,
        _ => format!("{}.{chain}", segments[..first].join(".")),
    })
}

/// A capitalized word (the fork's `^[A-Z][\w$]*$`).
fn is_class_segment(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_uppercase())
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$')
}
