//! `scala_exact_name_filter`: the candidates a Scala reference may keep in exact-name matching.

use crate::scala_site::ScalaSite;
use resolve_base_text::is_plain_identifier;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::ReferenceKind;

/// Fork `scalaBare` (`name-matcher.ts:14566`): a Scala call by a plain name (`is_plain_identifier`).
fn is_scala_bare_call(r: &UnresolvedRef) -> bool {
    r.language == Language::Scala
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && is_plain_identifier(&r.reference_name)
}

/// The Scala branch of the fork's `matchByExactName` filter (`name-matcher.ts:14578`): `None` when it does not apply
/// to `r`, else a predicate that keeps a candidate when it returns true. A bare Scala call keeps only the members in
/// scope where it is written (`ScalaSite::admits`, fork `isScalaMemberInScope`); its site is read once per
/// reference, and only as far as a candidate needs; its files are read through `memo`, once per resolver.
pub fn scala_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a ExactNameMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if !is_scala_bare_call(r) {
        return None;
    }
    let site = ScalaSite::new(r, ctx, memo);
    Some(Box::new(move |n: &Node| site.admits(n)))
}
