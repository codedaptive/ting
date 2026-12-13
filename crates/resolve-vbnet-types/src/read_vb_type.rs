//! `read_vb_type`: the VB.NET type written at a point in a line.

use std::sync::LazyLock;

use regex::Regex;

use crate::split_vb_args::split_vb_args;
use crate::vb_close_paren::vb_close_paren;
use crate::vb_type::VbType;

/// A dotted name after optional whitespace: the type's name and what qualifies it.
static HEAD: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*([A-Za-z_][A-Za-z0-9_.]*)").ok());
/// `(Of`: type arguments follow.
static OF_LIST: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)^\s*\(\s*Of\b").ok());
/// The `Of` opening a type argument list's first item.
static OF_PREFIX: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)^Of\s+").ok());
/// A plain identifier, the only last segment that names a type.
static IDENTIFIER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").ok());
/// Keywords that stand where a type would and are not one.
static NOT_A_TYPE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:New|Of|As|In|Out|From|With)$").ok());
/// An array suffix: `()`, `(,)`, also after a nullable `?`.
static ARRAY_SUFFIX: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*\??\s*\(\s*,*\s*\)").ok());

/// The type written at byte `at` of `text` (`List(Of Foo)`, `String()`, `Integer?`, `Global.A.B`) by its last
/// name: its `Of` arguments read the same way (`?` for one that does not read), the names before the last lowercased
/// as its qualifier without a leading `Global`, and an array when `()` or `(,)` follows. `None` when no type starts
/// there, the argument list does not close, or the last name is a keyword such as `New` (fork `readType`,
/// vbnet-receivers.ts:143-169).
pub fn read_vb_type(text: &str, at: usize) -> Option<VbType> {
    let head = HEAD.as_ref()?.captures(text.get(at..)?)?;
    let mut i = at + head.get(0)?.end();
    let mut args = None;
    if OF_LIST.as_ref()?.is_match(&text[i..]) {
        let open = i + text[i..].find('(')?;
        i = vb_close_paren(text, open)? + 1;
        args = Some(type_args(text, open)?);
    }
    let mut segments: Vec<&str> = head.get(1)?.as_str().split('.').collect();
    let name = segments.pop()?;
    if !IDENTIFIER.as_ref()?.is_match(name) || NOT_A_TYPE.as_ref()?.is_match(name) {
        return None;
    }
    let qualifier: Vec<String> = segments
        .iter()
        .enumerate()
        .map(|(k, s)| (k, s.to_lowercase()))
        .filter(|(k, s)| !(*k == 0 && s == "global"))
        .map(|(_, s)| s)
        .collect();
    Some(VbType {
        name: name.to_string(),
        array: ARRAY_SUFFIX.as_ref()?.is_match(&text[i..]),
        qualifier: (!qualifier.is_empty()).then_some(qualifier),
        args,
        ..VbType::default()
    })
}

/// The type arguments of the `(Of …)` list opening at byte `open`, `?` standing for one that does not read.
fn type_args(text: &str, open: usize) -> Option<Vec<VbType>> {
    let of = OF_PREFIX.as_ref()?;
    let unread = || VbType { name: "?".to_string(), ..VbType::default() };
    Some(
        split_vb_args(text, open)?
            .iter()
            .map(|a| read_vb_type(&of.replace(a, ""), 0).unwrap_or_else(unread))
            .collect(),
    )
}
