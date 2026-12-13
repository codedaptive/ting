//! `csharp_global_usings`: the `global using X;` of the C# files under a directory.

use std::collections::HashSet;
use std::sync::{Arc, LazyLock};

use crate::is_static_word::is_static_word;
use crate::remember::remember;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use regex::Regex;

// Fork `name-matcher.ts:8130` without its `(?!static\b)` (`is_static_word`); JavaScript's ASCII `\w` written out, and
// its `\s` at a line start with U+FEFF added (JavaScript's `\s` matches a byte-order mark, Rust's does not). A compile
// error finds no using.
static GLOBAL_USING: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^[\s\x{FEFF}]*global\s+using\s+([A-Za-z0-9_.]+)\s*;"));

/// Fork `csharpGlobalUsings` (`name-matcher.ts:8121-8134`): the namespaces of the `global using X;` (not `static`) of
/// the indexed `.cs` files under `dir` (`None`: the whole repository). Files are read through `memo`; the answer is
/// kept there per directory.
pub(crate) fn csharp_global_usings(
    dir: Option<&str>,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Arc<HashSet<String>> {
    remember(&memo.csharp.global_usings, dir.unwrap_or(".").to_owned(), || {
        let prefix = dir.map_or_else(String::new, |dir| format!("{dir}/"));
        let mut usings = HashSet::new();
        let Ok(global_using) = &*GLOBAL_USING else {
            return Arc::new(usings);
        };
        for file in ctx.get_all_files().iter().filter(|f| f.ends_with(".cs") && f.starts_with(&prefix)) {
            let Some(text) = memo.file(ctx, file) else {
                continue;
            };
            let found = global_using.captures_iter(&text.text).filter_map(|c| c.get(1)).map(|m| m.as_str());
            usings.extend(found.filter(|name| !is_static_word(name)).map(str::to_owned));
        }
        Arc::new(usings)
    })
}
