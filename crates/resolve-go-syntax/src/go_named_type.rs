//! `go_named_type`: the named type a Go declaration writes.

use std::sync::LazyLock;

use regex::Regex;

use resolve_go_declarations::is_go_type_keyword;

/// `*pkg.T[args]`: an optional pointer, a name or a qualified name, optional type arguments (fork line 3277).
static NAMED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\*?\s*([A-Za-z_][A-Za-z0-9_]*)(?:\s*\.\s*([A-Za-z_][A-Za-z0-9_]*))?\s*(?:\[.*\])?$").ok()
});

/// The named type `written` declares, as `T` or `pkg.T`, its pointer and type arguments dropped: `types.ID` for
/// `*types.ID`, `sets.Set` for `sets.Set[string]` (fork `goNamedType`, `src/resolution/name-matcher.ts:3270-3280`).
/// `None` for a type literal (a slice, map, channel, function, struct or interface) or a variadic `...T`.
pub fn go_named_type(written: &str) -> Option<String> {
    let found = NAMED.as_ref()?.captures(written.trim())?;
    let name = found.get(1)?.as_str();
    if is_go_type_keyword(name) {
        return None;
    }
    Some(match found.get(2) {
        Some(member) => format!("{name}.{}", member.as_str()),
        None => name.to_string(),
    })
}
