//! `is_ruby_bare_call`: whether a reference is a Ruby call by a bare method name.

use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, ReferenceKind};

/// Fork `rubyBare` (`name-matcher.ts:14557`): a Ruby `calls` reference whose name is `^[A-Za-z_]\w*[?!]?$`
/// (JavaScript's `\w` being ASCII).
pub fn is_ruby_bare_call(r: &UnresolvedRef) -> bool {
    let name = r.reference_name.strip_suffix(['?', '!']).unwrap_or(&r.reference_name);
    r.language == Language::Ruby
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
