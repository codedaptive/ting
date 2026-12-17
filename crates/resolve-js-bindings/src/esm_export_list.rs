//! `esm_export_list`: the names an ES module exports through its export lists.

use std::collections::HashSet;

use crate::has_esm_export::has_cjs_export;
use crate::has_esm_export::has_esm_export;
use crate::has_esm_export::has_import_statement;
use resolve_base_cache::has_match;
use resolve_base_cache::cached_regex::cached_regex;
use ::strip_comments_strings::blank_string_contents;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};

/// Adds to `names` what `item` reads from each `,`-separated item of the first group `pattern` captures, at every
/// match in `text`.
fn listed_names(pattern: &str, text: &str, item: fn(&str) -> Option<String>, names: &mut HashSet<String>) {
    let Some(re) = cached_regex(pattern) else { return };
    for caps in re.captures_iter(text) {
        let list = caps.iter().skip(1).flatten().next().map_or("", |m| m.as_str());
        names.extend(list.split(',').filter_map(item));
    }
}

/// The local name of an `export { … }` item: `type` dropped, the part before ` as ` (fork `:2175`).
fn local_name(item: &str) -> Option<String> {
    let item = item.trim();
    let item =
        item.strip_prefix("type").filter(|rest| rest.starts_with(char::is_whitespace)).map_or(item, str::trim_start);
    let local = cached_regex(r"\s+as\s+").map_or(item, |re| re.split(item).next().unwrap_or(item)).trim();
    (!local.is_empty()).then(|| local.to_owned())
}

/// The names a file exports through its lists (fork `name-matcher.ts:2169-2189`), or `None` when it is no ES module:
/// no `import` or `export` in code, or a CommonJS export or `declare global` (whose names are global). The lists are
/// `export { a, b as c }` (local names, `type` dropped), `export default x` / `export = x`, and the shorthand and value
/// names of `export default { … }` and `return { … }` (a composable hands its functions out through its result).
pub(crate) fn esm_export_list(source: &str) -> Option<HashSet<String>> {
    let code = blank_string_contents(&strip_comments_for_regex(source, CommentLang::TypeScript), None);
    let module = (has_import_statement(&code) || has_esm_export(&code))
        && !has_cjs_export(source)
        && !has_match(r"\bdeclare\s+global\b", &code);
    if !module {
        return None;
    }
    let mut names = HashSet::new();
    listed_names(r"(?m)^[ \t]*export\s+(?:type\s+)?\{([^}]*)\}", source, local_name, &mut names);
    let default_name = r"(?m)^[ \t]*export\s+(?:default|=)\s+([A-Za-z_$][\w$]*)\s*;?\s*$";
    listed_names(default_name, source, |name| Some(name.to_owned()), &mut names);
    listed_names(r"(?m)^[ \t]*export\s+default\s+\{([^}]*)\}|\breturn\s*\{([^{}]*)\}", &code, |item| {
        let value = item.rsplit(':').next().unwrap_or(item);
        cached_regex(r"^\s*([A-Za-z_$][\w$]*)\s*$").and_then(|re| re.captures(value).map(|c| c[1].to_owned()))
    }, &mut names);
    Some(names)
}
