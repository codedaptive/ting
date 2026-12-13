//! `php_receiver_guesses`: a PHP member call no typed receiver decided, guessed from the receiver's and method's names.

use resolve_receiver_words::{keeps_type_receiver_open, names_external_type};
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

/// The fork's `matchMethodCall` after its typed step as it runs for PHP (name-matcher.ts:25106-25546), in its order: a
/// receiver naming a class (`class_receiver_strategy`, :25106-25175); a receiver written as an outside type stops
/// here unless a same-family node of that name keeps it open (`names_external_type`, `keeps_type_receiver_open`,
/// :25211-25220); a receiver named after a class (`capitalized_receiver_strategy`, :25242-25294), skipped when
/// `declared`, the typed step having found the project's declaration of the receiver's type (`declaredReceiver`,
/// :25245); then a guess by the method's name (`method_name_strategy`, :25314-25542).
pub(crate) fn php_receiver_guesses(
    receiver: &str,
    method: &str,
    declared: bool,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    search: &resolve_language_api::Searches<'_>,
) -> Option<ResolvedRef> {
    if let Some(found) = (search.by_class)(receiver, method) {
        return Some(found);
    }
    if names_external_type(receiver, r.language)
        && !ctx.get_nodes_by_name(receiver).iter().any(|n| {
            same_language_family(n.language, r.language) && keeps_type_receiver_open(n.kind, r.language)
        })
    {
        return None;
    }
    let capitalized = if declared { None } else { (search.capitalized)(receiver, method) };
    capitalized.or_else(|| (search.by_method)(receiver, method))
}
