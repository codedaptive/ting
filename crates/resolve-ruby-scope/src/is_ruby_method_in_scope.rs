//! `is_ruby_method_in_scope`: whether a bare Ruby call inside a class body can mean a method.

use crate::ruby_ancestry::ruby_ancestry;
use crate::ruby_file_scopes::ruby_file_scopes;
use resolve_type_memo::RubyMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Node, NodeKind};

/// Whether a bare Ruby call `r` can mean `method` (fork `isRubyMethodInScope`, `name-matcher.ts:8866-8876`): a
/// receiver-less call is a call on `self`, so written inside a class body it reaches only the methods of that class's
/// ancestry (`ruby_ancestry`, extended modules included). A method with no `::` owner, or a call whose innermost
/// class or module is a module or that has none (a spec's block, a script), is not judged: a module's methods run on
/// whatever includes it.
pub(crate) fn is_ruby_method_in_scope(
    method: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &RubyMemo,
) -> bool {
    let Some(cut) = method.qualified_name.rfind("::") else {
        return true;
    };
    let scopes = ruby_file_scopes(&r.file_path, ctx, memo);
    let Some(here) = scopes.iter().find(|n| n.start_line <= r.line && n.end_line >= r.line) else {
        return true;
    };
    if here.kind != NodeKind::Class {
        return true;
    }
    let owner = &method.qualified_name[..cut];
    ruby_ancestry(&here.qualified_name, ctx, memo, false).iter().any(|q| q == owner)
}
