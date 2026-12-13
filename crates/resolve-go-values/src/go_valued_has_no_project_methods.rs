//! `go_valued_has_no_project_methods`: whether a Go value's type has none of the project's methods.

use resolve_base_model::context::ResolutionContext;

use resolve_go_syntax::is_go_type_literal;
use resolve_go_types::{GoTypeText, go_alias_target, go_named_type_decls};
use resolve_go_memo::GoMemo;

/// Whether a Go value of type `t` has no method the project declares: a pointer to a pointer, a type literal, a type
/// from outside the project or a predeclared one, or an alias of such a type. A type parameter or a type the index
/// can't tell is not ruled out (fork `goValuedHasNoProjectMethods`, `src/resolution/name-matcher.ts:27008-27021`).
pub fn go_valued_has_no_project_methods(t: &GoTypeText, ctx: &dyn ResolutionContext, go: &GoMemo) -> bool {
    let text = t.text.strip_prefix('*').unwrap_or(&t.text);
    if text.starts_with('*') || is_go_type_literal(text) {
        return true;
    }
    match go_named_type_decls(&GoTypeText { text: text.to_string(), ..t.clone() }, ctx, go) {
        None => false,
        Some(None) => true,
        Some(Some((_, nodes))) => nodes.iter().all(|n| go_alias_target(n, ctx, go) == Some(None)),
    }
}
