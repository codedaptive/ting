//! Stable flag order in the human diagnostic.
use serde_json::Value;
pub(super) fn diagnostic_flags(f: &Value) -> String {
    let flags = [
        ("pinned", "pinned"),
        ("named", "named"),
        ("entry", "entry"),
        ("central", "central"),
        ("spine", "spine"),
        ("lowValue", "low-value"),
        ("generated", "generated"),
        ("ambientDeclaration", "ambient-decl"),
    ]
    .into_iter()
    .filter(|(key, _)| f[*key].as_bool() == Some(true))
    .map(|(_, label)| label)
    .collect::<Vec<_>>();
    if flags.is_empty() {
        "-".into()
    } else {
        flags.join(" ")
    }
}
