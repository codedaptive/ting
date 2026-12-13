//! `existence_name`: the name the resolver's pre-filter looks up for a reference.

use resolve_qualified::erlang_existence_name;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use std::borrow::Cow;

/// The name the existence check looks up (fork index.ts:1866-1883). An ArkTS chained attribute carries one leading dot
/// (`.titleStyle`) that routes it to the decorator-gated matcher, while the symbol is indexed under the bare name, so
/// that one dot is removed (index.ts:1866-1875). A C or C++ name written from the global scope (`::memset`,
/// `::ns::f`) exists when the name under the `::` does, so that one `::` is removed (index.ts:1879-1883). Every other
/// reference takes the Erlang step: an Erlang call-site arity is removed (`erlang_existence_name`), and any other name
/// is unchanged.
pub fn existence_name(r: &UnresolvedRef) -> Cow<'_, str> {
    let bare = match r.language {
        Language::Arkts => r.reference_name.strip_prefix('.'),
        Language::Cpp | Language::C => r.reference_name.strip_prefix("::"),
        _ => None,
    };
    bare.map_or_else(|| erlang_existence_name(r), Cow::Borrowed)
}
