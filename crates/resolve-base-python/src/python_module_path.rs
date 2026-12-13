//! The dotted module a Python import of `source` names.

/// The dotted module an import from `source` naming `name` gives: a namespace import (`import a.b [as m]`) its
/// `source`; a from-import `source` joined with `name`, with no `.` between when `source` is only dots
/// (`from . import mod` is `.mod`, `from .. import mod` is `..mod`) and with one otherwise (`from .pkg import mod` is
/// `.pkg.mod`, `from pkg import mod as m` is `pkg.mod`). `name` is the module name the caller picked (the exported
/// name, or the fork's local name for an exported `*`); a namespace import ignores it.
///
/// The fork writes the dots rule two ways: `source.endsWith('.')` (import-resolver.ts:3742-3746, index.ts:3709-3713)
/// and `/^\.+$/.test(source)` (name-matcher.ts:1225-1226). They agree on every source Python accepts: a from-import's
/// source ends in `.` only when it is all dots (`from pkg. import x` is a syntax error), so one rule serves them all.
pub fn python_module_path(source: &str, name: &str, is_namespace: bool) -> String {
    if is_namespace {
        source.to_string()
    } else if !source.is_empty() && source.chars().all(|c| c == '.') {
        format!("{source}{name}")
    } else {
        format!("{source}.{name}")
    }
}
