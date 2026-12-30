use std::sync::LazyLock;

use regex::Regex;

use super::{code_matches::code_matches, mask_swift::mask_swift};

static READ: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"\bgetenv\s*\(|\bProcessInfo\s*(?:\.\s*processInfo|\(\s*\))\s*\.\s*environment\b").ok()
});
static INFO: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\bProcessInfo\b").ok());
static PROPERTY: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\.\s*environment\b").ok());

pub(crate) fn swift_reads(text: &str) -> bool {
    let mask = mask_swift(text);
    code_matches(text, &mask, &READ).next().is_some()
        || (code_matches(text, &mask, &INFO).next().is_some()
            && code_matches(text, &mask, &PROPERTY)
                .any(|m| !mask[m.end()..].trim_start().starts_with('(')))
}
