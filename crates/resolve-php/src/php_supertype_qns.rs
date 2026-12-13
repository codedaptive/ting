//! `php_supertype_qns`: the traits a PHP type uses and the types it extends.

use crate::php_type_qn::php_type_qn;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use std::ops::Range;

/// The qualified names of the traits PHP type `decl` uses, then of those it extends: the order PHP finds a method in
/// (fork `phpSupertypeQns`, `name-matcher.ts:9316-9347`). The declaration line is the first line from `decl`'s start,
/// short of its last line, naming `class|interface|trait|enum <name>` (case-insensitively), since a declaration starts
/// at its attributes (Drupal's `#[ContentEntityType(…)]`); else its start line. `extends` is read from the 12 lines
/// from there joined by spaces; trait `use` lists (one per line or one list across lines) from up to 80 lines after
/// it, within the declaration, before the first line holding the word `function`. Each name is resolved through the
/// file's namespace and imports (`php_type_qn`). Computed on every call; the fork's per-context memo returns the same.
pub(crate) fn php_supertype_qns(decl: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    let lines = file_lines(ctx, &decl.file_path).unwrap_or_else(|| Vec::new().into());
    let line_at = |i: i64| usize::try_from(i).ok().and_then(|i| lines.get(i)).map_or("", String::as_str);
    let start = i64::from(decl.start_line) - 1;
    let last = i64::from(decl.end_line) - 1;
    let named = cached_regex(&format!(
        r"(?i)(?-u:\b)(?:class|interface|trait|enum)\s+{}(?-u:\b)",
        ::regex::escape(&decl.name)
    ));
    let mut at = start;
    while at < last && !named.as_ref().is_some_and(|re| re.is_match(line_at(at))) {
        at += 1;
    }
    if at >= last {
        at = start;
    }
    let head = lines[js_slice(lines.len(), at, at + 12)].join(" ");
    let body_lines = &lines[js_slice(lines.len(), at + 1, i64::from(decl.end_line).min(at + 81))];
    let function = cached_regex(r"(?-u:\b)function(?-u:\b)");
    let first_function = body_lines
        .iter()
        .position(|l| function.as_ref().is_some_and(|re| re.is_match(l)))
        .unwrap_or(body_lines.len());
    let body = body_lines[..first_function].join("\n");
    let mut names: Vec<String> = Vec::new();
    if let Some(re) = cached_regex(r"(?m)^\s*use\s+([A-Za-z0-9_\\,\s]+?)\s*[;{]") {
        for used in re.captures_iter(&body) {
            names.extend(used[1].split(',').map(str::trim).filter(|t| !t.is_empty()).map(String::from));
        }
    }
    let extended = cached_regex(r"(?-u:\b)extends\s+([^{]*?)(?:(?-u:\b)implements(?-u:\b)|\{)")
        .and_then(|re| re.captures(&head).map(|c| c[1].to_string()))
        .unwrap_or_default();
    if let Some(re) = cached_regex(r"\\?[A-Za-z_][A-Za-z0-9_\\]*") {
        names.extend(re.find_iter(&extended).map(|m| m.as_str().to_string()));
    }
    names.iter().map(|n| php_type_qn(n, &decl.file_path, ctx)).collect()
}

/// The index range JavaScript's `Array.prototype.slice(from, to)` takes from an array of `len` items: a negative
/// bound counts from the end, and each is clamped to the array.
fn js_slice(len: usize, from: i64, to: i64) -> Range<usize> {
    let n = i64::try_from(len).unwrap_or(i64::MAX);
    let clamp = |i: i64| usize::try_from(if i < 0 { (n + i).max(0) } else { i.min(n) }).unwrap_or(0);
    let (from, to) = (clamp(from), clamp(to));
    from..to.max(from)
}
