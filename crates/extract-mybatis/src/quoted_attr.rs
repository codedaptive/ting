//! `quoted_attr`: the fork's `/\b<name>\s*=\s*(["'])([^"']+)\1/` reads of a MyBatis attribute.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use ::source_files::js::js_view;

/// The attributes the extractor reads. The fork's backreference `\1` has no `regex` form; as the value excludes
/// both quote characters, `"([^"']+)"|'([^"']+)'` matches exactly what it matches.
const NAMES: [&str; 5] = ["namespace", "id", "resultType", "parameterType", "databaseId"];

static PATTERNS: LazyLock<Vec<Option<Regex>>> = LazyLock::new(|| {
    NAMES.iter().map(|name| js_regex(&format!(r#"\b{name}\s*=\s*(?:"([^"']+)"|'([^"']+)')"#), "")).collect()
});

/// The value of the first `name="…"` or `name='…'` in `attrs` (the units of an opening tag's attribute text), as
/// the fork's `exec` finds it: a whole-word name, spaces allowed around `=`, a non-empty value without quotes.
/// None when there is none, or when `name` is not one of the attributes the extractor reads.
pub(crate) fn quoted_attr(attrs: &[u16], name: &str) -> Option<String> {
    let at = NAMES.iter().position(|n| *n == name)?;
    let re = PATTERNS.get(at)?.as_ref()?;
    let view = js_view(attrs);
    let caps = re.captures(&view)?;
    let value = caps.get(1).or_else(|| caps.get(2))?;
    Some(String::from_utf16_lossy(&attrs[value.start()..value.end()]))
}
