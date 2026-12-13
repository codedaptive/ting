//! `ruby_scope_at`: the qualified name of the class or module around a Ruby reference.

use crate::ruby_file_scopes::ruby_file_scopes;
use resolve_type_memo::RubyMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// The qualified name of the innermost class or module around `r`, or `""` at the top of its file (fork
/// `rubyScopeAt`, `name-matcher.ts:9029-9039`).
pub fn ruby_scope_at(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &RubyMemo) -> String {
    ruby_file_scopes(&r.file_path, ctx, memo)
        .iter()
        .find(|n| n.start_line <= r.line && n.end_line >= r.line)
        .map_or_else(String::new, |n| n.qualified_name.clone())
}
