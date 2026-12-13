//! `objc_synthesized`: the ivars a `@synthesize` line names for its properties.

use std::sync::LazyLock;

use regex::Regex;

/// Fork `/^\s*@synthesize\s+([^;]+);/` (name-matcher.ts:8570).
static SYNTHESIZE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*@synthesize\s+([^;]+);").ok());

/// Fork `/^\w+$/` (name-matcher.ts:8573), `\w` ASCII as in JavaScript.
static WORD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_]+$").ok());

/// What a `@synthesize` line backs each property with, as (ivar, property) in written order (fork
/// name-matcher.ts:8570-8574): `@synthesize name = mName` names the ivar `mName`, a bare `@synthesize name` the ivar
/// `name`; an item with no property name or an ivar that is not one word is passed over. Empty for any other line.
pub(crate) fn objc_synthesized(line: &str) -> Vec<(String, String)> {
    let (Some(synthesize), Some(word)) = (SYNTHESIZE.as_ref(), WORD.as_ref()) else {
        return Vec::new();
    };
    let Some(c) = synthesize.captures(line) else {
        return Vec::new();
    };
    c[1].split(',')
        .filter_map(|item| {
            let mut parts = item.split('=').map(str::trim);
            let name = parts.next().filter(|n| !n.is_empty())?;
            let ivar = parts.next().unwrap_or(name);
            word.is_match(ivar).then(|| (ivar.to_string(), name.to_string()))
        })
        .collect()
}
