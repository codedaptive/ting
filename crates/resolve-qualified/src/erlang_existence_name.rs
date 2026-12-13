//! `erlang_existence_name`: the Erlang step of the pre-filter's lookup name (`existence_name` in the driver).

use crate::is_erlang_arity::is_erlang_arity;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use std::borrow::Cow;

/// The reference name the existence check uses (fork index.ts:1876-1878): an Erlang reference carries its call-site
/// arity (`parse_body/2`, `m::f/12`) while the name index holds bare names, so a trailing `/` and one to three ASCII
/// decimals are removed. Every other name, and every other language's, is unchanged.
pub fn erlang_existence_name(r: &UnresolvedRef) -> Cow<'_, str> {
    let name = r.reference_name.as_str();
    if r.language != Language::Erlang {
        return Cow::Borrowed(name);
    }
    match name.rsplit_once('/') {
        Some((head, arity)) if is_erlang_arity(arity) => Cow::Borrowed(head),
        _ => Cow::Borrowed(name),
    }
}
