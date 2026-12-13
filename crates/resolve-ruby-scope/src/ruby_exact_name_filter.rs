//! `ruby_exact_name_filter`: the candidates a Ruby reference may keep in exact-name matching.

use crate::is_ruby_bare_call::is_ruby_bare_call;
use crate::is_ruby_method_in_scope::is_ruby_method_in_scope;
use resolve_type_memo::RubyMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// The Ruby branch of the fork's `matchByExactName` filter (`name-matcher.ts:14589`): `None` when `r` is no bare Ruby
/// call (`is_ruby_bare_call`, fork `14557`), else a predicate that keeps a method only when the call can reach it
/// from where it is written (`is_ruby_method_in_scope`), and every other kind. The site's class, its ancestry and the
/// mixins it reads are kept in `memo`, the resolver's, so every reference and candidate shares them.
pub fn ruby_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a RubyMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if !is_ruby_bare_call(r) {
        return None;
    }
    Some(Box::new(move |n: &Node| n.kind != NodeKind::Method || is_ruby_method_in_scope(n, r, ctx, memo)))
}
