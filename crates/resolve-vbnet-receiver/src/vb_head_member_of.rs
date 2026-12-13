//! `vb_head_member_of`: the field, property or Module variable the bare name before a VB.NET dot reads.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

use crate::is_vb_me::is_vb_me;
use crate::is_vb_outside_namesake::is_vb_outside_namesake;
use crate::vb_member_around::vb_member_around;
use crate::vb_unescaped::vb_unescaped;
use resolve_vbnet_binding::vb_local_binding;
use resolve_vbnet_source::vb_project_of;
use resolve_vbnet_kinds::{VB_VALUE_KINDS, is_vb_module};

/// The field, property, constant or variable a bare name `head` before the dot reads as well, where VB.NET binds the
/// name to one (`Button1` in `Button1.Text`; fork `headMemberOf`, vbnet-receivers.ts:1648-1681): the member the name
/// reads at `r` (`vb_member_around`). `None` for `Me`, `MyClass`, `MyBase` and `{T}`; when the reference's raw line
/// does not start, at its column, with the name (bracketed or not) and then a dot after spaces or tabs (a `With`
/// block's `.Text`); for a local or parameter of the name; for a method, or the member the reference is in; for
/// another project's `Module` member; and for an outside namesake (`is_vb_outside_namesake`).
pub fn vb_head_member_of(head: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    if head.starts_with('{') || is_vb_me(head) {
        return None;
    }
    let name = vb_unescaped(head);
    let line = ctx
        .read_lines(&r.file_path)
        .and_then(|lines| lines.get((r.line as usize).checked_sub(1)?).cloned())
        .unwrap_or_default();
    if !starts_access(&line, r.column as usize, name) || vb_local_binding(name, r, ctx).is_some() {
        return None;
    }
    let found = vb_member_around(name, r, ctx)?;
    let member = &found.node;
    if !VB_VALUE_KINDS.contains(&member.kind) || member.id == r.from_node_id {
        return None;
    }
    // Another project's Module is one this code cannot name without a reference to it.
    let foreign = vb_project_of(&member.file_path, ctx) != vb_project_of(&r.file_path, ctx);
    let qn = &member.qualified_name;
    if foreign && qn.rfind("::").is_some_and(|cut| cut > 0 && is_vb_module(&qn[..cut], ctx)) {
        return None;
    }
    (!is_vb_outside_namesake(member, &found.args, ctx)).then_some(found.node)
}

/// Whether `line` at `column` holds `name`, case aside, or `[name]`, then a `.` after any spaces or tabs.
fn starts_access(line: &str, column: usize, name: &str) -> bool {
    let bytes = line.as_bytes();
    let bracketed = bytes.get(column) == Some(&b'[');
    let mut at = column + usize::from(bracketed);
    if line.get(at..at + name.len()).is_none_or(|text| text.to_lowercase() != name.to_lowercase()) {
        return false;
    }
    at += name.len();
    if bracketed {
        if bytes.get(at) != Some(&b']') {
            return false;
        }
        at += 1;
    }
    while matches!(bytes.get(at), Some(b' ' | b'\t')) {
        at += 1;
    }
    bytes.get(at) == Some(&b'.')
}
