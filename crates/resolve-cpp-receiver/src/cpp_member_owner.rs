//! `cpp_member_owner`: the class whose scope a C++ caller's body is in.

use resolve_cpp_syntax::cpp_parent_scope;
use resolve_cpp_templates::is_cpp_class;
use resolve_base_model::context::{file_lines, ResolutionContext};
use shared_model::{Node, NodeKind};
use regex::Regex;

/// Whether the first three lines of `caller` (a function node) write its head as a member of the class whose last
/// segment ends `owner`: `Cls::fn(`, `Cls<T>::fn(` or `Cls::~fn(` (fork `cppWrittenMemberOwner`,
/// name-matcher.ts:19019-19024). `\b` is ASCII, as JavaScript's is.
fn writes_member_head(caller: &Node, owner: &str, ctx: &dyn ResolutionContext) -> bool {
    let Some(lines) = file_lines(ctx, &caller.file_path) else {
        return false;
    };
    let start = (caller.start_line as usize).saturating_sub(1).min(lines.len());
    let end = (caller.start_line as usize + 2).min(lines.len()).max(start);
    let cls = owner.rsplit("::").next().unwrap_or(owner);
    let pattern = format!(
        r"(?-u:\b){}\s*(?:<[^<>;{{}}]*>\s*)?::\s*~?{}\s*\(",
        regex::escape(cls),
        regex::escape(&caller.name)
    );
    Regex::new(&pattern).is_ok_and(|head| head.is_match(&lines[start..end].join(" ")))
}

/// The qualified name of the class whose scope the C++ `caller`'s body is in (fork `cppMemberOwner` and
/// `cppWrittenMemberOwner`, name-matcher.ts:19005-19032): a class, struct or union's own; a method or function's, the
/// qualified name before its last `::` when that is a class, or when the scope around it is one (a class declared in
/// another and defined where the index has no node for it). A function node counts only when its head is written
/// `Cls::fn(`. None for a free function, a namespace's function and any other node.
pub(crate) fn cpp_member_owner(caller: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    if is_cpp_class(caller) {
        return Some(caller.qualified_name.clone());
    }
    if !matches!(caller.kind, NodeKind::Method | NodeKind::Function) {
        return None;
    }
    let owner = cpp_parent_scope(&caller.qualified_name);
    if owner.is_empty() {
        return None;
    }
    if matches!(caller.kind, NodeKind::Function) && !writes_member_head(caller, owner, ctx) {
        return None;
    }
    let is_class = |q: &str| ctx.get_nodes_by_qualified_name(q).iter().any(is_cpp_class);
    let outer = cpp_parent_scope(owner);
    (is_class(owner) || (!outer.is_empty() && is_class(outer))).then(|| owner.to_owned())
}
