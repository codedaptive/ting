//! `es5_prototype_method`: a method assigned onto an ES5 constructor function's prototype.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

/// Whether `line` holds `prototype` as a whole word (the fork's `/\bprototype\b/`, whose `\w` is ASCII
/// `[A-Za-z0-9_]`; `$` is not a word character there).
fn has_prototype_word(line: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    line.match_indices("prototype").any(|(at, found)| {
        !line[..at].ends_with(word) && !line[at + found.len()..].starts_with(word)
    })
}

/// `cls().method` on an ES5 constructor function (fork `matchNewReceiverCall`'s fallback, name-matcher.ts:31211-31221):
/// exactly one function named `cls` in the call's language family, and in its file exactly one function or method
/// named `method` whose start line mentions `prototype` (`Params.prototype.render = function render() {}`). That one
/// binds at 0.8 as an instance method; anything else gives `None`.
pub(crate) fn es5_prototype_method(
    cls: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let ctors: Vec<_> = ctx
        .get_nodes_by_name(cls)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Function && same_language_family(n.language, r.language))
        .collect();
    let [ctor] = ctors.as_slice() else {
        return None;
    };
    let content = ctx.read_file(&ctor.file_path).unwrap_or_default();
    let on_proto: Vec<_> = ctx
        .get_nodes_in_file(&ctor.file_path)
        .into_iter()
        .filter(|n| {
            n.name == method
                && matches!(n.kind, NodeKind::Function | NodeKind::Method)
                && n.start_line
                    .checked_sub(1)
                    .and_then(|i| content.lines().nth(i as usize))
                    .is_some_and(has_prototype_word)
        })
        .collect();
    match on_proto.as_slice() {
        [only] => Some(ResolvedRef::new(r, &only.id, 0.8, ResolvedBy::InstanceMethod)),
        _ => None,
    }
}
