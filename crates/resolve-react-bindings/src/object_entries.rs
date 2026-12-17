//! `object_entries`: an object literal's own properties and spreads (4fdda779 frameworks/react.ts:1917-1931).

use std::sync::LazyLock;

use regex::Regex;

use resolve_base_text::is_plain_identifier as is_identifier;
use crate::js_regex::js_regex;
use crate::object_entries_type::ObjectEntries;
use crate::top_level_items::top_level_items;

static SPREAD: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^\.\.\.\s*((?s:.)+)$"));
// The fork's quoted key `(["'])([A-Za-z_$][\w$]*)\2`, its back-reference written out as one branch per quote.
static PAIR: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    js_regex(
        r#"^(?:([A-Za-z_$][\w$]*)|"([A-Za-z_$][\w$]*)"|'([A-Za-z_$][\w$]*)')\s*:\s*((?s:.)+)$"#,
    )
});
static METHOD: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^(async\s+)?([A-Za-z_$][\w$]*)\s*\("));

/// The entries of an object literal's inside. A later property of the same name replaces an earlier one.
pub fn object_entries(text: &str) -> ObjectEntries {
    let mut out = ObjectEntries::default();
    let (Ok(spread), Ok(pair), Ok(method)) = (SPREAD.as_ref(), PAIR.as_ref(), METHOD.as_ref())
    else {
        return out;
    };
    for entry in top_level_items(text).into_iter().filter(|e| !e.is_empty()) {
        if let Some(c) = spread.captures(entry) {
            out.spreads.push(c[1].to_string());
        } else if let Some(c) = pair.captures(entry) {
            let key = c
                .get(1)
                .or(c.get(2))
                .or(c.get(3))
                .map_or("", |m| m.as_str());
            out.props.insert(key.to_string(), c[4].to_string());
        } else if let Some(c) = method.captures(entry) {
            let prefix = c.get(1).map_or("", |m| m.as_str());
            let after = &entry[c.get(0).map_or(0, |m| m.end()) - 1..];
            out.props
                .insert(c[2].to_string(), format!("{prefix}function {after}"));
        } else if is_identifier(entry) {
            out.props.insert(entry.to_string(), entry.to_string());
        }
    }
    out
}
