//! `VbMemberPath` and `vb_member_path`: a VB.NET member read as the extractor sends it, in parts.

use std::sync::LazyLock;

use regex::Regex;

/// The fork's `VB_MEMBER_PATH`; `[0-9A-Za-z_]` is its ASCII `\w`.
static VB_MEMBER_PATH: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"^(\{[^{}]+\}|\[?[A-Za-z_][0-9A-Za-z_]*\]?)((?:\.\[?[A-Za-z_][0-9A-Za-z_]*\]?)*)\.(\[?[A-Za-z_][0-9A-Za-z_]*\]?)$",
    )
    .ok()
});

/// A member read (or a `With` block's call) in parts: the receiver (a name, `Me`, `MyClass`, `MyBase`, or `{T}` for a
/// value of a type the code writes), each member read through it, and the member used last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VbMemberPath {
    pub(crate) head: String,
    pub(crate) links: Vec<String>,
    pub(crate) member: String,
}

/// `name` as a member path (fork `VB_MEMBER_PATH`, vbnet-receivers.ts:1438-1445): `AppSession.SessionId`, `x.Normal`,
/// `Me._h.Title`, `{BoolParam}.Switch`; the middle links are as written, brackets kept. `None` when it is not one.
pub(crate) fn vb_member_path(name: &str) -> Option<VbMemberPath> {
    let caps = VB_MEMBER_PATH.as_ref()?.captures(name)?;
    let links = match &caps[2] {
        "" => Vec::new(),
        middle => middle[1..].split('.').map(str::to_string).collect(),
    };
    Some(VbMemberPath { head: caps[1].to_string(), links, member: caps[3].to_string() })
}
