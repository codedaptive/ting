//! Build Vapor's grouped-variable and group-closure prefix map in source pass order.

use crate::vapor_route_arguments::vapor_route_arguments;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// `let name = parent.grouped(args)`: group 1 the new name, group 2 the parent, group 3 the arguments.
static GROUPED: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)let\s+([A-Za-z0-9_]+)\s*=\s*([A-Za-z0-9_]+)\.grouped\s*\(([^)]*)\)")
});

/// `parent.group(args) { name in`: group 1 the parent, group 2 the arguments, group 3 the closure's name.
static GROUP_CLOSURE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)([A-Za-z0-9_]+)\.group\s*\(([^)]*)\)\s*\{\s*([A-Za-z0-9_]+)\s+in")
});

pub(crate) fn vapor_group_prefixes(safe: &str) -> HashMap<String, String> {
    let mut prefixes = HashMap::new();
    if let Ok(pattern) = GROUPED.as_ref() {
        for capture in pattern.captures_iter(safe) {
            let path = vapor_route_arguments(
                prefixes.get(&capture[2]).map_or("", String::as_str),
                &capture[3],
                false,
            );
            prefixes.insert(capture[1].to_string(), path);
        }
    }
    if let Ok(pattern) = GROUP_CLOSURE.as_ref() {
        for capture in pattern.captures_iter(safe) {
            let path = vapor_route_arguments(
                prefixes.get(&capture[1]).map_or("", String::as_str),
                &capture[2],
                false,
            );
            prefixes.insert(capture[3].to_string(), path);
        }
    }
    prefixes
}
