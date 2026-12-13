//! `go_member_function_ref`: a Go method value through a variable or a type's name.

use crate::go_field_chain_call::go_field_chain_call;
use resolve_receiver_words::receiver_link;
use resolve_call_syntax::is_python_property;
use resolve_receiver_words::shares_receiver_word;
use resolve_go_types::{go_declared_type_package, go_has_no_project_methods, go_method_on_type};
use resolve_go_values::go_valued_has_no_project_methods;
use resolve_go_memo::GoMemo;
use crate::infer_go_local_receiver::infer_go_local_receiver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{same_language_family, ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{Language, NodeKind};

/// The Go method value `receiver.member` whose receiver is no import (the Go branch of fork `matchMemberFunctionRef`,
/// name-matcher.ts:330-347), as a function ref: a local bound from a type assertion takes the asserted type's method
/// or none; a receiver declared as a type literal, a type from outside the project or an alias of one, or given a
/// value of such a type, none; a typed receiver the method of its type in the package that declares it
/// (`go_method_on_type`); else, when exactly one Go struct or interface is named like the receiver (`Mux.Get`), that
/// type's method, and none when several are. An untyped receiver no struct or interface is named like takes the
/// fork's unique-name fallback (:384-392, `lone_member`). A receiver with a `.` of its own takes the field chain's
/// answer alone (`go_field_chain_call`, :331), an instance-method edge at 0.85 or none.
pub fn go_member_function_ref(
    receiver: &str,
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    if receiver.contains('.') {
        return go_field_chain_call(receiver, member, r, ctx, go);
    }
    let by = ResolvedBy::FunctionRef;
    let (inferred, decl) = infer_go_local_receiver(receiver, r, ctx, go);
    if let Some(asserted) = decl.asserted {
        return asserted.and_then(|a| go_method_on_type(&a.name, member, r, ctx, go, Some(&a.dir), 0.9, by, 0));
    }
    let declared_outside = match &decl.declared {
        Some(declared) => declared.as_deref().is_none_or(|d| go_has_no_project_methods(d, r, ctx, go)),
        None => false,
    };
    let valued_outside = match &decl.valued {
        Some(valued) => valued.as_ref().is_none_or(|v| go_valued_has_no_project_methods(v, ctx, go)),
        None => false,
    };
    if declared_outside || valued_outside {
        return None;
    }
    if let Some(type_name) = inferred {
        let file = decl.file.as_deref().unwrap_or(&r.file_path);
        let pkg_dir = go_declared_type_package(decl.raw.as_deref(), file, ctx, go);
        return go_method_on_type(&type_name, member, r, ctx, go, pkg_dir.as_deref(), 0.9, by, 0);
    }
    let named = ctx
        .get_nodes_by_name(receiver)
        .iter()
        .filter(|n| n.language == Language::Go && matches!(n.kind, NodeKind::Struct | NodeKind::Interface))
        .count();
    match named {
        0 => lone_member(receiver, member, r, ctx),
        1 => go_method_on_type(receiver, member, r, ctx, go, None, 0.9, by, 0),
        _ => None,
    }
}

/// The fork's unique-name fallback (name-matcher.ts:384-392, its `result` at :300-307): every node named `member` in
/// the reference's language family must be exactly one function or method, excluding the referencing node. A Go
/// member scores 0.8. A lone method stands only when the receiver is named after its owner (`shares_receiver_word`
/// on `receiver_link`): a veto on the one candidate, never a filter that would promote another.
fn lone_member(receiver: &str, member: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let mut pool = ctx
        .get_nodes_by_name(member)
        .into_iter()
        .filter(|n| same_language_family(n.language, r.language));
    let target = pool.next()?;
    let taken = pool.next().is_none()
        && matches!(target.kind, NodeKind::Function | NodeKind::Method)
        && target.id != r.from_node_id
        && !is_python_property(target.language, target.kind, target.start_line, || ctx.read_lines(&target.file_path))
        && (target.kind != NodeKind::Method || shares_receiver_word(receiver_link(receiver), &target));
    taken.then(|| ResolvedRef::new(r, &target.id, 0.8, ResolvedBy::FunctionRef))
}
