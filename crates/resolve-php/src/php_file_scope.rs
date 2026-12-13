//! `php_file_scope`: a PHP file's namespace and its `use` imports.

use crate::php_file_scope_type::PhpFileScope;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;

/// The `namespace` and `use A\B\C [as D];` / `use A\B\{C, D as E};` imports of `file` (fork `phpFileScope`,
/// `name-matcher.ts:9275-9300`). Imports are read from the text before the first line that opens a type
/// declaration, since a trait `use` inside a class body is not one; a declaration at the very start of the file, or
/// none, leaves the whole text to read, as the fork's `search(...) >>> 0 || length` does. A leading `\` is dropped
/// from each name. Computed on every call; the fork's per-context memo returns the same value.
pub(crate) fn php_file_scope(file: &str, ctx: &dyn ResolutionContext) -> PhpFileScope {
    let text = ctx.read_file(file).unwrap_or_default();
    let namespace = cached_regex(r"(?m)^\s*namespace\s+([A-Za-z0-9_\\]+)\s*[;{]")
        .and_then(|re| re.captures(&text).map(|c| c[1].to_string()))
        .unwrap_or_default();
    let header_end = cached_regex(
        r"(?m)^\s*(?:(?:abstract|final|readonly)\s+)*(?:class|trait|interface|enum)\s",
    )
    .and_then(|re| re.find(&text))
    .map(|m| m.start())
    .filter(|&at| at > 0)
    .unwrap_or(text.len());
    let header = &text[..header_end];
    let mut uses = Vec::new();
    if let Some(re) = cached_regex(
        r"(?m)^\s*use\s+(?:function\s+|const\s+)?([A-Za-z0-9_\\]+)(?:\s+as\s+([A-Za-z0-9_]+))?\s*;",
    ) {
        for m in re.captures_iter(header) {
            let fqn = m[1].strip_prefix('\\').unwrap_or(&m[1]);
            let alias = m.get(2).map_or_else(|| last_segment(fqn), |a| a.as_str());
            set(&mut uses, alias, fqn.to_string());
        }
    }
    let grouped =
        cached_regex(r"(?m)^\s*use\s+(?:function\s+|const\s+)?([A-Za-z0-9_\\]+)\\\{([^}]*)\}\s*;");
    let item = cached_regex(r"^\s*([A-Za-z0-9_\\]+)(?:\s+as\s+([A-Za-z0-9_]+))?\s*$");
    if let (Some(grouped), Some(item)) = (grouped, item) {
        for m in grouped.captures_iter(header) {
            let prefix = m[1].strip_prefix('\\').unwrap_or(&m[1]);
            for part in m[2].split(',') {
                let Some(named) = item.captures(part) else { continue };
                let alias = named.get(2).map_or_else(|| last_segment(&named[1]), |a| a.as_str());
                set(&mut uses, alias, format!("{prefix}\\{}", &named[1]));
            }
        }
    }
    PhpFileScope { namespace, uses }
}

fn last_segment(name: &str) -> &str {
    name.rsplit('\\').next().unwrap_or(name)
}

fn set(uses: &mut Vec<(String, String)>, alias: &str, fqn: String) {
    match uses.iter_mut().find(|(a, _)| a == alias) {
        Some(entry) => entry.1 = fqn,
        None => uses.push((alias.to_string(), fqn)),
    }
}
