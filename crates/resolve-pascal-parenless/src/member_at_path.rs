//! `member_at_path`: what a dotted Pascal name's last link is declared as.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

use resolve_pascal_calls::{PathHead, head_of};
use resolve_pascal_routines::{is_class_kind, routine_keyword};
use resolve_pascal_types::{member_in_hierarchy, type_of_member};
use resolve_pascal_units::{unit_declaration, unit_file_named};
use crate::path_member::PathMember;
use resolve_pascal_outline::PascalMemo;

/// The declaration the last link of `path` (`["FProvider", "Value"]`) reaches from a routine of class `cls` (the
/// fork's `memberAtPath`, pascal-scope.ts:526-571): a member of what the links before it are declared to be, a
/// field's or property's type, a function's result, from the head (see `head_of`); with `unit`, the declaration a
/// unit's name qualifies (`Utils.Helper`, `mormot.core.os.GetTickCount64`, the longest dotted unit name the links
/// make when the first link is nothing else). A constructor called on a class gives an instance of it: one the
/// class declares, or `Create`, which the project's classes inherit from outside it (`TLog.Create.Write`). `None`
/// when a link reaches nothing.
pub(crate) fn member_at_path(
    path: &[&str],
    cls: Option<&Node>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<PathMember> {
    let mut head = head_of(path.first()?, cls, r, ctx, memo);
    let mut rest = &path[1..];
    if head.is_none() {
        for k in (2..path.len()).rev() {
            if let Some(unit_file) = unit_file_named(&path[..k].join(".").to_lowercase(), &r.file_path, ctx, memo) {
                head = Some(PathHead { type_node: None, class_ref: false, unit_file: Some(unit_file) });
                rest = &path[k..];
                break;
            }
        }
    }
    let head = head?;
    let mut type_node = head.type_node;
    let mut class_ref = head.class_ref;
    if let Some(unit_file) = &head.unit_file {
        let (name, tail) = rest.split_first()?;
        let decl = unit_declaration(unit_file, &name.to_lowercase(), &r.file_path, ctx, memo)?;
        if tail.is_empty() {
            return Some(PathMember { node: decl, unit: true });
        }
        class_ref = is_class_kind(decl.kind);
        type_node = if class_ref { Some(decl) } else { type_of_member(&decl, ctx, memo) };
        rest = tail;
    }
    for (i, link) in rest.iter().enumerate() {
        let ty = type_node.as_ref()?;
        let lower = link.to_lowercase();
        let member = member_in_hierarchy(ty, &lower, ctx, memo);
        if i + 1 == rest.len() {
            return member.map(|node| PathMember { node, unit: false });
        }
        let constructs = |m: &Node| routine_keyword(m, ctx, memo) == Some("constructor");
        if class_ref && member.as_ref().map_or(lower == "create", constructs) {
            class_ref = false;
            continue;
        }
        type_node = type_of_member(&member?, ctx, memo);
        class_ref = false;
    }
    None
}
