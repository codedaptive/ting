//! `match_parenless_ref`: the routine a parenless Pascal name reaches in its scope.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Node};
use serde_json::{json, Map};

use crate::assigned_routine_type::assigned_routine_type;
use resolve_pascal_units::class_by_qualified_name;
use resolve_pascal_routines::{class_of_routine, routine_keyword, yields_value};
use resolve_pascal_calls::declaration_in_scope;
use resolve_pascal_outline::{PascalMemo, is_routine, needs_arguments, pascal_routine_names};
use crate::member_through_path::member_through_path;
use crate::parse_parenless::{ParenlessRef, parse_parenless};
use resolve_pascal_types::returns_routine_type;
use crate::parenless_mode::ParenlessMode;

/// The routine a parenless Pascal name (see `parse_parenless`) reaches, or `None` (the fork's
/// `matchPascalParenlessRef`, pascal-scope.ts:82-135). A name no project routine has is settled first, save with
/// `args`, whose chain may end at data holding a routine. The class is the one `@Class` names, else the class of the
/// routine the reference comes from. One link is the routine its scope declares first (see `declaration_in_scope`;
/// data there links nothing); more is the routine the last link is declared as (see `member_through_path`). The edge
/// is a call, or a `references` edge with metadata `fnRef: true` for a method pointer (see `edge_kind`).
pub fn match_parenless_ref(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<ResolvedRef> {
    let ParenlessRef { mode, target, class, path } = parse_parenless(&r.reference_name)?;
    let links: Vec<&str> = path.iter().map(String::as_str).collect();
    let last = links.last()?.to_lowercase();
    if mode != ParenlessMode::Args && !pascal_routine_names(ctx, memo).contains(&last) {
        return None;
    }
    let cls = match &class {
        Some(qualified_name) => class_by_qualified_name(qualified_name, &r.file_path, ctx, memo),
        None => ctx.get_node_by_id(&r.from_node_id).and_then(|routine| class_of_routine(&routine, ctx, memo)),
    };
    let found = match links.as_slice() {
        [_] => declaration_in_scope(&last, cls.as_ref(), r, ctx, memo).filter(|f| is_routine(&f.node)),
        _ => member_through_path(&links, cls.as_ref(), r, mode == ParenlessMode::Args, ctx, memo),
    }?;
    let kind = edge_kind(mode, target.as_deref(), &found.node, cls.as_ref(), r, ctx, memo)?;
    let mut resolved = ResolvedRef::new(r, &found.node.id, found.confidence, found.resolved_by);
    resolved.edge_kind = Some(kind);
    if kind == EdgeKind::References {
        // A method pointer is a function used as a value, as `@Handler` is (pascal-scope.ts:132).
        resolved.metadata = Some(Map::from_iter([("fnRef".to_string(), json!(true))]));
    }
    Some(resolved)
}

/// The edge `routine` gets (pascal-scope.ts:101-125). With its arguments written, it runs. Given to a target, it is a
/// method pointer when the target's declared type is a routine type and a value otherwise (the mode decides where the
/// declaration doesn't say), save a function whose result is a routine type, called for it. Written without
/// arguments, a routine that needs some is a method pointer, save a constructor, which links nothing (its name then
/// means an inherited one outside the project, `TObject.Create`); so is a procedure read for a value, and an event's
/// method. A pointer in a statement or a receiver links nothing; anything else runs.
fn edge_kind(
    mut mode: ParenlessMode,
    target: Option<&str>,
    routine: &Node,
    cls: Option<&Node>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<EdgeKind> {
    if mode == ParenlessMode::Args {
        return Some(EdgeKind::Calls);
    }
    if let Some(target) = target {
        if let Some(routine_typed) = assigned_routine_type(target, cls, r, ctx, memo) {
            mode = if routine_typed { ParenlessMode::Ref } else { ParenlessMode::Read };
        }
        if mode == ParenlessMode::Ref && returns_routine_type(routine, ctx, memo) {
            mode = ParenlessMode::Read;
        }
    }
    let needs_args = needs_arguments(routine);
    if needs_args && routine_keyword(routine, ctx, memo) == Some("constructor") {
        return None;
    }
    let pointer = mode == ParenlessMode::Ref
        || needs_args
        || (mode != ParenlessMode::Call && !yields_value(routine, ctx, memo));
    if pointer && matches!(mode, ParenlessMode::Call | ParenlessMode::Recv) {
        return None;
    }
    Some(if pointer { EdgeKind::References } else { EdgeKind::Calls })
}
