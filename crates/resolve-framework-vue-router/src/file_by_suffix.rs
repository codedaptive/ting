//! `file_by_suffix`: the file a specifier names through an alias the resolver does not know (fork
//! frameworks/vue-router.ts:383-399).

use resolve_framework_route_table::app_root_for;
use ::resolve_base_model::context::ResolutionContext;
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::LazyLock;

/// :387: leading alias segments (`@/`, `#/`, `~/`, `$lib/`; after the sigil, `[\w-]`: ASCII word characters and `-`)
/// and `./` or `../` segments.
static ALIAS_PREFIX: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^(?:[@#~$][0-9A-Za-z_-]*/|\.{1,2}/)+"));

/// :383: the endings tried after the specifier.
const COMPONENT_EXTENSIONS: [&str; 10] =
    ["", ".vue", ".tsx", ".jsx", ".ts", ".js", "/index.vue", "/index.tsx", "/index.ts", "/index.js"];

/// The one indexed file under `from_file`'s app root whose path is, or ends at a `/` with, the specifier without its
/// alias prefix plus one of the component endings. `None` when the specifier has no such prefix, nothing is left
/// without it, or no file or several match.
pub(crate) fn file_by_suffix(spec: &str, from_file: &str, ctx: &dyn ResolutionContext) -> Option<String> {
    let prefix = ALIAS_PREFIX.as_ref().ok()?.find(spec)?;
    let rest = &spec[prefix.end()..];
    if rest.is_empty() {
        return None;
    }
    let root = app_root_for(from_file);
    let hits: BTreeSet<String> = ctx
        .get_all_files()
        .into_iter()
        .filter(|file| {
            file.starts_with(&root)
                && COMPONENT_EXTENSIONS.iter().any(|ext| {
                    let tail = format!("{rest}{ext}");
                    *file == tail || file.ends_with(&format!("/{tail}"))
                })
        })
        .collect();
    let mut hits = hits.into_iter();
    match (hits.next(), hits.next()) {
        (Some(file), None) => Some(file),
        _ => None,
    }
}
