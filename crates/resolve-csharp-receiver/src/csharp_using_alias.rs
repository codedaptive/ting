//! `csharp_using_alias`: the type a C# file's `using Name = …;` aliases a name to.

use std::collections::HashMap;
use std::sync::Arc;

use resolve_csharp_scope::remember;
use resolve_name_memo::ExactNameMemo;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

/// Fork's alias pattern (name-matcher.ts:6943), with JavaScript's ASCII `\w` written out: `using A = B.C;`,
/// `global using A = global::B.C<T>;`, one per line.
const ALIAS: &str = r"(?m)^\s*(?:global\s+)?using\s+([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(?:global::)?([A-Za-z0-9_.]+)\s*(?:<[^;>]*>)?\s*;";

/// Fork `csharpUsingAlias` (name-matcher.ts:6932-6949): the simple name (last dotted segment) of the type that the
/// calling file's `using name = Some.Namespace.Type;` (or `global using`) aliases `name` to; the last such line
/// wins. `None` for a name that is not one identifier, an unreadable file or no alias. Each file's aliases are read
/// once and kept in `exact` (fork `CSHARP_ALIASES`, :6926), until it is cleared.
pub(crate) fn csharp_using_alias(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
) -> Option<String> {
    let identifier = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !identifier {
        return None;
    }
    let aliases = remember(&exact.csharp.aliases, r.file_path.clone(), || Arc::new(file_aliases(&r.file_path, ctx)));
    aliases.get(name).cloned()
}

/// Each alias the file declares, to the simple name (last dotted segment) of its type, the last line written winning;
/// none for an unreadable file.
fn file_aliases(file: &str, ctx: &dyn ResolutionContext) -> HashMap<String, String> {
    let (Some(source), Some(alias)) = (ctx.read_file(file), cached_regex(ALIAS)) else {
        return HashMap::new();
    };
    alias
        .captures_iter(&source)
        .filter_map(|c| Some((c[1].to_owned(), c[2].rsplit('.').next()?.to_owned())))
        .collect()
}
