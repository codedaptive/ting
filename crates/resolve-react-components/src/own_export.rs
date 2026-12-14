//! `own_export`: the local name a module's own `export` gives a name (4fdda779 frameworks/react.ts:606-620).

use ::resolve_base_exports::local_export_aliases;
use regex::Regex;

use crate::default_exported_name::default_exported_name;
use resolve_react_bindings::js_regex;

/// `export default Page` (and the other forms `default_exported_name` reads) for `default`; `export function
/// Component`, `export const Component` for a name; else the local name an `export { Page as Component }` clause
/// gives it. `None` when the module has none.
pub(crate) fn own_export(source: &str, name: &str) -> Option<String> {
    if name == "default" {
        if let Some(declared) = default_exported_name(source) {
            return Some(declared);
        }
    } else if declares_exported(source, name) {
        return Some(name.to_string());
    }
    local_export_aliases(source)
        .into_iter()
        .find(|(exported, _)| exported == name)
        .map(|(_, local)| local)
}

/// `\bexport\s+(?:async\s+)?(?:const|let|var|function|class)\s+NAME(?![\w$])`, the look-ahead checked by hand at
/// every match start.
fn declares_exported(source: &str, name: &str) -> bool {
    let pattern = format!(
        r"\bexport\s+(?:async\s+)?(?:const|let|var|function|class)\s+{}",
        regex::escape(name)
    );
    let Ok(declaration): Result<Regex, _> = js_regex(&pattern) else {
        return false;
    };
    let b = source.as_bytes();
    let mut from = 0;
    while let Some(m) = declaration.find_at(source, from) {
        if b.get(m.end())
            .is_none_or(|&c| !c.is_ascii_alphanumeric() && c != b'_' && c != b'$')
        {
            return true;
        }
        // `export` is ASCII, so the byte after a match's start is a char boundary.
        from = m.start() + 1;
    }
    false
}
