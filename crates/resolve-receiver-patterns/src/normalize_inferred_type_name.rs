//! `normalize_inferred_type_name`: a captured type expression as a simple type name.

/// Words a receiver pattern can capture where a type would stand (fork `NON_TYPE_RECEIVER_TOKENS`).
const NON_TYPE_RECEIVER_TOKENS: [&str; 16] = [
    "this",
    "self",
    "super",
    "new",
    "return",
    "await",
    "yield",
    "typeof",
    "null",
    "nil",
    "None",
    "true",
    "false",
    "True",
    "False",
    "undefined",
];

/// A captured type expression as a simple type name (fork `normalizeInferredTypeName`): `<…>` groups (one level each)
/// and `&`/`*` markers dropped, then the last `.`/`:`-separated segment; `None` for nothing left or a word that is no
/// type (`self`, `nil`, `return`, …).
pub fn normalize_inferred_type_name(raw: &str) -> Option<String> {
    let mut cleaned = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(open) = rest.find('<') {
        let Some(close) = rest[open..].find('>') else {
            break;
        };
        cleaned.push_str(&rest[..open]);
        rest = &rest[open + close + 1..];
    }
    cleaned.push_str(rest);
    let cleaned: String = cleaned.chars().filter(|&c| c != '&' && c != '*').collect();
    let seg = cleaned
        .trim()
        .split(['.', ':'])
        .filter(|s| !s.is_empty())
        .last()?;
    (!NON_TYPE_RECEIVER_TOKENS.contains(&seg)).then(|| seg.to_string())
}
