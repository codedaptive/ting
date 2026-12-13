//! `objc_class_head`: the `@interface` or `@implementation` head a line opens with.

use std::sync::LazyLock;

use regex::Regex;

/// A class head past attribute macros (fork name-matcher.ts:8525): group 1 the keyword, group 2 the class, then a
/// protocol list or a macro, and group 3 the category in `(…)`, empty for a class extension's `()`.
static HEAD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:[A-Z][A-Z0-9_]*(?:\([^)]*\))?\s+)*@(interface|implementation)\s+([A-Za-z0-9_]+)\s*(?:<[^>]*>\s*|[A-Z][A-Z0-9_]*\([^)]*\)\s*)?(?:\(\s*([A-Za-z0-9_]*)\s*\))?").ok()
});

/// The head `line` opens with (fork name-matcher.ts:8525-8535), as (where the head ends in `line`, whether it is an
/// `@interface`, the class, the category): the category is `Some("")` for a class extension `@interface Name ()`,
/// `Some(name)` for a category and `None` for neither. `None` when the line opens no head.
pub(crate) fn objc_class_head(line: &str) -> Option<(usize, bool, String, Option<String>)> {
    let c = HEAD.as_ref()?.captures(line)?;
    Some((
        c.get(0)?.end(),
        &c[1] == "interface",
        c[2].to_string(),
        c.get(3).map(|m| m.as_str().to_string()),
    ))
}
