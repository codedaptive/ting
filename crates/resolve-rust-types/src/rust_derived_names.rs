//! `rust_derived_names`: only attributes attached to the selected owner declare its derives.

use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_context::RustCx;
use resolve_base_cache::cached_regex::cached_regex;
use shared_model::Node;
use regex::Regex;
use std::sync::LazyLock;

/// A `derive(…)` attribute's list: group 1 the derived paths.
static DERIVE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\bderive\s*\(([^()]*)\)"));

pub fn rust_derived_names(decl: &Node, cx: RustCx) -> Vec<String> {
    let Some(scopes) = rust_scopes_of(&decl.file_path, cx) else {
        return vec![];
    };
    let start = rust_node_offset(decl, &scopes.line_starts, cx);
    let pattern = format!(r"\b(?:struct|enum|union)\s+{}\b", regex::escape(&decl.name));
    let Some(keyword) = cached_regex(&pattern).and_then(|re| {
        re.find(scopes.code.get(start..)?)
            .map(|m| start + m.start())
    }) else {
        return vec![];
    };
    // Cap attribute lookback at 2000 bytes to bound prefix scanning; older attributes supply no evidence.
    // Advance to a scalar boundary before slicing because the budget is in bytes, not characters.
    let mut window = keyword.saturating_sub(2000);
    while !scopes.code.is_char_boundary(window) {
        window += 1;
    }
    let attrs = resolve_base_cache::owned_captures(
        r"((?:#\s*\[(?:[^\[\]]|\[[^\[\]]*\])*\]\s*)+)(?:pub(?:\s*\([^()]*\))?\s+)?$",
        &scopes.code[window..keyword],
    );
    let Some(attrs) = attrs else {
        return vec![];
    };
    let Ok(re) = DERIVE.as_ref() else {
        return vec![];
    };
    re.captures_iter(&attrs[1])
        .flat_map(|m| {
            m[1].split(',')
                .filter_map(|p| p.trim().rsplit("::").next().map(str::to_string))
                .collect::<Vec<_>>()
        })
        .collect()
}
