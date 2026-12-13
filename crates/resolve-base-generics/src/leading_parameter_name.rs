//! `leading_parameter_name`: the name a type-parameter item declares.

use std::sync::OnceLock;

use regex::Regex;

fn annotations() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"^\s*(?:@[A-Za-z0-9_.]+(?:\([^()]*\))?\s*)+")
            .expect("the annotation pattern is a valid regex")
    })
}

fn first_name() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"^\s*(?:(?:in|out|reified|const|typename|class|struct)\s+|[+\-']\s*)*([A-Za-z_][A-Za-z0-9_]*)",
        )
        .expect("the type-parameter pattern is a valid regex")
    })
}

/// The parameter an item of a `<...>` or `[...]` list declares: past annotations (`@sp(Int, Long) A`, `@NonNull T`),
/// variance (`+A`, `out T`) and keywords (`reified T`, `typename T`).
pub(super) fn leading_parameter_name(item: &str) -> Option<&str> {
    let bare = annotations().find(item).map_or(item, |m| &item[m.end()..]);
    first_name()
        .captures(bare)
        .map(|c| c.get(1).map_or("", |m| m.as_str()))
}
