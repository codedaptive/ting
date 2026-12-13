//! `erlang_arity_name`: the function name and arity of a bare Erlang `f/N` reference.

use crate::is_erlang_arity::is_erlang_arity;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// `(name, arity)` of an unqualified Erlang `calls` or `references` reference written `name/arity` (fork
/// name-matcher.ts:32726-32733, `^(.+)/(\d{1,3})$`): the name is everything before the last `/` and is never empty,
/// the arity one to three ASCII decimals. A qualified name (`m::f/2`) is left to the qualified-name rule; anything
/// else is `None`.
pub fn erlang_arity_name(r: &UnresolvedRef) -> Option<(&str, &str)> {
    let name = r.reference_name.as_str();
    let kind_fits = matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::Calls | EdgeKind::References)
    );
    if r.language != Language::Erlang || name.contains("::") || !kind_fits {
        return None;
    }
    name.rsplit_once('/')
        .filter(|(head, arity)| !head.is_empty() && is_erlang_arity(arity))
}
