//! `is_ruby_bare_call`: whether a reference is a Ruby call by a bare method name.

use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Language, ReferenceKind};

/// Fork `rubyBare` (`name-matcher.ts:14557`): a Ruby `calls` reference whose name is `^[A-Za-z_]\w*[?!]?$`
/// (JavaScript's `\w` being ASCII).
pub fn is_ruby_bare_call(r: &UnresolvedRef) -> bool {
    let name = r.reference_name.strip_suffix(['?', '!']).unwrap_or(&r.reference_name);
    r.language == Language::Ruby
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && resolve_base_text::is_ascii_identifier(name)
}
