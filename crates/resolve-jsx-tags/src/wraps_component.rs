//! `wraps_component`: the fork's `WRAPPER_CALL_RE` (4fdda779 callback-synthesizer.ts:73-75).

use std::sync::LazyLock;

use regex::Regex;

static WRAPPER_CALL: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\b(?:styled|memo|forwardRef)\s*\(\s*[A-Z]"));

/// Whether `content` wraps a component in a call that renders it without a tag: `styled(ActionButton)`,
/// `memo(Button)`, `forwardRef(Render)`. The `regex` crate's `\b` and `\s` are Unicode's where the fork's are
/// JavaScript's; they differ only next to non-ASCII letters and spaces.
pub fn wraps_component(content: &str) -> bool {
    WRAPPER_CALL
        .as_ref()
        .is_ok_and(|re| re.is_match(content))
}
