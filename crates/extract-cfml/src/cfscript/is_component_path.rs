//! The fork's `COMPONENT_PATH` (cfscript.ts), `/^[A-Za-z_][\w$-]*(?:\.[A-Za-z_][\w$-]*)*$/`.

/// Whether `name` is a component name or dotted component path (`Batch`, `contenscms.core.queue.Batch`): segments
/// split at `.`, each a letter or `_` then letters, digits, `_`, `$` or `-`.
pub(crate) fn is_component_path(name: &str) -> bool {
    name.split('.').all(|segment| {
        let mut chars = segment.chars();
        chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '-'))
    })
}
