//! `csharp_exact_name_filter`: the candidates a C# or Razor reference may keep in exact-name matching.

use resolve_csharp_scope::csharp_type_arity_fits;
use resolve_csharp_scope::is_csharp_member_in_scope;
use crate::is_csharp_nested_type_in_scope::is_csharp_nested_type_in_scope;
use resolve_csharp_scope::is_csharp_type_kind;
use crate::is_csharp_type_visible::is_csharp_type_visible;
use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::ReferenceKind;

/// The fork's `^[A-Za-z_]\w*$` (`name-matcher.ts:14565`, `14678`), JavaScript's `\w` being ASCII.
fn is_plain_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The C# and Razor branches of the fork's `matchByExactName` filter: `None` for a reference of another language,
/// else a predicate that keeps a candidate when it returns true.
/// - A C# call or reference by a plain name (`csharpBare`, `name-matcher.ts:14565`) keeps a member only when it is in
///   scope there (`is_csharp_member_in_scope`, `14579`).
/// - A C# plain name keeps a C# type only when it can reach it as a nested type, and, from another file, sees its
///   namespace (`is_csharp_nested_type_in_scope`, `is_csharp_type_visible`, `14678-14679`).
/// - A C# or Razor name written with type arguments keeps a type declaring as many (`csharp_type_arity_fits`,
///   `14680`).
///
/// What the rules read (files, usings, hierarchies) is kept in `memo`, so each is worked out once per resolver.
pub fn csharp_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a ExactNameMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if !matches!(r.language, Language::Csharp | Language::Razor) {
        return None;
    }
    let csharp_plain = r.language == Language::Csharp && is_plain_name(&r.reference_name);
    let bare = csharp_plain
        && matches!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls | EdgeKind::References));
    Some(Box::new(move |n: &Node| {
        let type_in_scope = || {
            is_csharp_nested_type_in_scope(n, r, ctx, memo)
                && (n.file_path == r.file_path || is_csharp_type_visible(n, r, ctx, memo))
        };
        (!bare || is_csharp_member_in_scope(n, r, ctx, memo))
            && !(csharp_plain && n.language == Language::Csharp && is_csharp_type_kind(n.kind) && !type_in_scope())
            && csharp_type_arity_fits(n, r, ctx, memo)
    }))
}
