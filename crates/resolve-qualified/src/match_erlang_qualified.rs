//! `match_erlang_qualified`: the Erlang rule for a `mod::f` or `mod::f/N` reference the exact lookup missed.

use crate::is_erlang_arity::is_erlang_arity;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;

/// Resolves a qualified Erlang reference after its exact qualified-name lookup missed (fork
/// name-matcher.ts:15299-15322). A name with an arity (`m::f/2`) names an arity nothing defines: `None`, never a
/// sibling arity. An arity-less name (`m::f`, a dynamic call whose arguments were not a literal) takes the one node of
/// `named` whose qualified name is `m::f/` and one to three decimals, at 0.85; several arities, or none, is `None`.
/// `named` is the nodes named like the last segment, as the qualified-name match keeps them. Other languages and
/// unqualified names are `None`.
pub(crate) fn match_erlang_qualified(r: &UnresolvedRef, named: Vec<Node>) -> Option<ResolvedRef> {
    let name = r.reference_name.as_str();
    if r.language != Language::Erlang || !name.contains("::") {
        return None;
    }
    if name
        .rsplit_once('/')
        .is_some_and(|(_, arity)| is_erlang_arity(arity))
    {
        return None;
    }
    let prefix = format!("{name}/");
    let mut arities = named.iter().filter(|n| {
        n.qualified_name
            .strip_prefix(&prefix)
            .is_some_and(is_erlang_arity)
    });
    match (arities.next(), arities.next()) {
        (Some(only), None) => Some(ResolvedRef::new(
            r,
            &only.id,
            0.85,
            ResolvedBy::QualifiedName,
        )),
        _ => None,
    }
}
