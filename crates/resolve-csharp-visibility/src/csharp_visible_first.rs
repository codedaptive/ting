//! `csharp_visible_first`: the class candidates a C# call's namespaces can see, first.

use crate::is_csharp_type_visible::is_csharp_type_visible;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;

/// Fork name-matcher.ts:25115-25119: `classes` reordered so that those a C# call written `receiver.…` can see by
/// namespace (`is_csharp_type_visible`, asked of the receiver as the type name) and those of other languages come
/// first, the rest after, each part in its order: serilog's `Some.InformationEvent()` in `Serilog.Tests` is its own
/// Support namespace's `Some`. The fork reorders only more than one candidate; one alone is kept as it is either way.
/// The files and namespace scopes are read through the resolver's `exact`.
pub fn csharp_visible_first(
    classes: Vec<Node>,
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
) -> Vec<Node> {
    let type_ref = UnresolvedRef { reference_name: receiver.to_owned(), ..r.clone() };
    let (visible, rest): (Vec<Node>, Vec<Node>) = classes
        .into_iter()
        .partition(|c| c.language != Language::Csharp || is_csharp_type_visible(c, &type_ref, ctx, exact));
    visible.into_iter().chain(rest).collect()
}
