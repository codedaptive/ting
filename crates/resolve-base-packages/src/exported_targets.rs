//! `exported_targets`: the `exports` targets for a subpath key.

use resolve_base_jsonc::OrderedJson;
use resolve_base_paths::escapes_root;
use resolve_base_paths::join_path;

/// `exports`' targets for `key` (`.` or `./utils`): the exact key's, else the single-`*` pattern with the longest
/// prefix, its `*` filled in with what the key has there. A key shorter than a pattern's prefix and suffix together
/// never matches; of equal prefixes the first declared wins.
pub(super) fn exported_targets(exports: &[(String, Vec<String>)], key: &str) -> Vec<String> {
    if let Some((_, exact)) = exports.iter().find(|(k, _)| k == key) {
        return exact.clone();
    }
    let mut best: Option<(usize, &str, &Vec<String>)> = None;
    for (pattern, targets) in exports {
        let Some((prefix, suffix)) = pattern.split_once('*') else {
            continue;
        };
        if suffix.contains('*') || key.len() < prefix.len() + suffix.len() {
            continue;
        }
        if !key.starts_with(prefix)
            || !key.ends_with(suffix)
            || best.is_some_and(|(len, ..)| prefix.len() <= len)
        {
            continue;
        }
        best = Some((
            prefix.len(),
            &key[prefix.len()..key.len() - suffix.len()],
            targets,
        ));
    }
    best.map_or_else(Vec::new, |(_, matched, targets)| {
        targets.iter().map(|t| t.replace('*', matched)).collect()
    })
}

/// Conditions an `exports` target is read through first: the ones TypeScript and the bundlers resolve by.
const RESOLVING: [&str; 6] = [
    "import",
    "require",
    "node",
    "module",
    "module-sync",
    "default",
];
/// `types`/`typings` come last: a declaration file is the package as tsc reads it, the implementation is what its
/// importers run. Any other condition (`browser`, a custom `@acme/source`) is in between.
const TYPES: [&str; 2] = ["types", "typings"];

fn tier(condition: &str) -> usize {
    if RESOLVING.contains(&condition) {
        0
    } else if TYPES.contains(&condition) {
        2
    } else {
        1
    }
}

/// A string is one target; an array is its items' targets in order; an object's conditions are read by tier (resolving
/// conditions, other conditions, types), by key order within each tier, each one nested. Anything else names none.
pub(super) fn export_targets(value: &OrderedJson) -> Vec<String> {
    match value {
        OrderedJson::String(target) => vec![target.clone()],
        OrderedJson::Array(items) => items.iter().flat_map(export_targets).collect(),
        OrderedJson::Object(conditions) => (0..3)
            .flat_map(|t| conditions.iter().filter(move |(key, _)| tier(key) == t))
            .flat_map(|(_, v)| export_targets(v))
            .collect(),
        _ => Vec::new(),
    }
}

/// `./src/index.ts` inside package `dir` as a project-relative path; `None` for an empty target, one that leaves the
/// package (`../x`), or an absolute one.
pub(super) fn package_target(dir: &str, target: &str) -> Option<String> {
    let trimmed = target.trim();
    if trimmed.is_empty() || trimmed.starts_with('/') {
        return None;
    }
    let inside = join_path("", trimmed);
    if escapes_root(&inside) {
        return None;
    }
    Some(join_path(dir, trimmed))
}
