//! `cpp_call_arguments`: the arguments a C++ call writes, as text.

use resolve_call_syntax::split_top_level;
use resolve_call_syntax::cpp_paren_list_after;
use crate::cpp_without_comments::cpp_without_comments;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// The arguments of the call to `name` at `r`, each as written and trimmed, comments blanked: the top-level pieces of
/// the first `name( … )` from `r`'s line and column on, read over twelve lines. `None` when no such list can be read;
/// an empty list for `name()` (fork `cppCallArguments`, name-matcher.ts:33191-33194).
pub(crate) fn cpp_call_arguments(r: &UnresolvedRef, name: &str, ctx: &dyn ResolutionContext) -> Option<Vec<String>> {
    let list = cpp_paren_list_after(ctx.read_lines(&r.file_path).as_deref(), r.line, r.column as usize, name)?;
    Some(split_top_level(&cpp_without_comments(&list)))
}
