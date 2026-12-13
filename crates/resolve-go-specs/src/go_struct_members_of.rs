//! `go_struct_members_of`: the fields and embedded types a Go struct declares.

use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_go_syntax::{go_closing_bracket, go_split_top_level};
use resolve_go_memo::GoMemo;
use crate::go_type_spec_of::go_type_spec_of;
use resolve_go_memo::GoStructMembers;

/// `struct {` (fork line 27683).
static OPEN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^struct\s*\{").ok());
/// A member's tag at its end: a raw or quoted string (fork line 27689).
static TAG: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r#"(?:`[^`]*`|"[^"]*")\s*$"#).ok());
/// An embedded type: `Base`, `*pkg.Base`, `Base[T]` (fork line 27691).
static EMBEDDED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?s)^\*?\s*([A-Za-z_][A-Za-z0-9_]*(?:\s*\.\s*[A-Za-z_][A-Za-z0-9_]*)?(?:\s*\[.*\])?)$").ok()
});
/// Named fields and their type: `a, b T` (fork line 27696).
static NAMED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?s)^([A-Za-z_][A-Za-z0-9_]*(?:\s*,\s*[A-Za-z_][A-Za-z0-9_]*)*)\s+(\S.*)$").ok()
});

/// The fields the Go struct `node` declares, by name, with the type each is written with, and the types it embeds
/// (`Base`, `pkg.Base`, `Base[T]`, a pointer's without its `*`), read from its type spec (fork `goStructMembers`,
/// `src/resolution/name-matcher.ts:27671-27703`). A tag is dropped. `None` when the spec is no `struct { … }`. Kept
/// per node id in `go`.
pub(crate) fn go_struct_members_of(
    node: &Node,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Rc<GoStructMembers>> {
    if let Some(hit) = go.struct_members.borrow().get(&node.id) {
        return hit.clone();
    }
    let members = read_members(node, ctx, go).map(Rc::new);
    go.struct_members.borrow_mut().insert(node.id.clone(), members.clone());
    members
}

/// `go_struct_members_of`' answer, read from the struct's spec.
fn read_members(node: &Node, ctx: &dyn ResolutionContext, go: &GoMemo) -> Option<GoStructMembers> {
    let spec = go_type_spec_of(node, ctx, go)?;
    let open = OPEN.as_ref()?.find(&spec.underlying)?;
    let close = go_closing_bracket(&spec.underlying, open.end() - 1).filter(|&c| c > 0)?;
    let (tag, embedded, named) = (TAG.as_ref()?, EMBEDDED.as_ref()?, NAMED.as_ref()?);
    let mut members = GoStructMembers { params: Rc::clone(&spec.params), ..GoStructMembers::default() };
    for raw in go_split_top_level(&spec.underlying[open.end()..close], "\n;") {
        let member = tag.replace(raw, "");
        let member = member.trim();
        if member.is_empty() {
            continue;
        }
        if let Some(found) = embedded.captures(member) {
            members.embedded.push(found[1].to_string());
            continue;
        }
        let Some(found) = named.captures(member) else { continue };
        for name in found[1].split(',') {
            members.fields.insert(name.trim().to_string(), found[2].to_string());
        }
    }
    Some(members)
}
