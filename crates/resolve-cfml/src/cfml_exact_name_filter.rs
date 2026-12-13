//! `cfml_exact_name_filter`: the candidates a bare CFML call may keep.

use resolve_name_memo::ExactNameMemo;
use crate::is_cfml_method_in_scope::is_cfml_method_in_scope;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

/// Fork `cfmlBare` (`name-matcher.ts:14558`): a CFML or CFScript call by a name matching `^[A-Za-z_]\w*$`.
fn is_cfml_bare_call(r: &UnresolvedRef) -> bool {
    matches!(r.language, Language::Cfml | Language::Cfscript)
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && resolve_base_text::is_ascii_identifier(&r.reference_name)
}

/// The CFML branch of the fork's `matchByExactName` filter (`name-matcher.ts:14590`): `None` when `r` is not a bare
/// CFML call, else a predicate that keeps a candidate unless it is a method out of `r`'s component scope
/// (`is_cfml_method_in_scope`). Functions, classes and every other kind are kept. The fork also applies it in
/// `matchFuzzy` (`32152`), before counting candidates. Files are read through `memo`, once per resolver.
pub(crate) fn cfml_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a ExactNameMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if !is_cfml_bare_call(r) {
        return None;
    }
    let in_scope = is_cfml_method_in_scope(r, ctx, memo);
    Some(Box::new(move |n: &Node| n.kind != NodeKind::Method || in_scope(n)))
}
