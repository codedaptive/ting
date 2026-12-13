//! `component_of`: the component a route entry's `component` value names (fork frameworks/vue-router.ts:198-207).

use crate::vue_layout::VueLayout;
use regex::Regex;
use std::sync::LazyLock;

/// :200: a lazy `import('…')`, capturing the specifier.
static LAZY_IMPORT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"\bimport\s*\(\s*['"`]([^'"`]+)['"`]"#));

/// :205: a capitalised identifier and nothing else.
static IDENTIFIER: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^\s*([A-Z][A-Za-z0-9_]*)\s*$"));

/// For a lazy import, its specifier's last segment without one extension (`@/views/Login.vue` is `Login`) and the
/// specifier; `None` when that tail is empty. Otherwise a capitalised identifier (`Profile`); anything else `None`.
pub(crate) fn component_of(value: &str) -> Option<VueLayout> {
    if let Some(spec) = LAZY_IMPORT.as_ref().ok()?.captures(value).and_then(|c| c.get(1)) {
        let spec = spec.as_str();
        let last = spec.rsplit('/').next().unwrap_or_default();
        let tail = match last.rfind('.') {
            Some(dot) if is_extension(&last[dot + 1..]) => &last[..dot],
            _ => last,
        };
        return (!tail.is_empty()).then(|| VueLayout { component: tail.to_string(), spec: Some(spec.to_string()) });
    }
    let ident = IDENTIFIER.as_ref().ok()?.captures(value)?.get(1)?;
    Some(VueLayout { component: ident.as_str().to_string(), spec: None })
}

/// :202: `\.\w+$`'s `\w+`, ASCII word characters, at least one.
fn is_extension(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
