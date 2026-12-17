//! `gate_dart_local`: a Dart call of a name a parameter or local binds calls that.

use crate::file_scopes::file_scopes;
use crate::name_column::name_column;
use resolve_dart_memo::Scope;
use shared_text::is_js_whitespace as is_js_space;
use resolve_base_text::is_plain_identifier;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Language, ReferenceKind};

/// The answer `found`, or `None` when it is a receiver-less Dart call (or a function passed by name) whose plain name
/// a parameter, loop variable, local or pattern variable around it binds (fork `gateDartLocal`,
/// `dart-local-scope.ts:50-77`). riverpod's `create(ref, arg)` calls its parameter, a bloc handler's `emit(…)` its
/// `Emitter` parameter, never `Bloc.emit`. The nearest binding around the reference decides: a local function
/// declared there is a node, and the call keeps the answer. A member, `this.create()`, `x.create()`,
/// `..create()`, the dot maybe ending the line before, keeps it whatever the locals are. The file is read through
/// `memo`, its scopes kept in `memo.dart`. `memo.file`'s lines drop a line's `\r`, as the resolver's `getFileLines`
/// does (fork `index.ts:1059`); only the gate's fallback for a context without it, `split('\n')` (`:62`), keeps it.
pub fn gate_dart_local(
    found: Option<ResolvedRef>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<ResolvedRef> {
    let call_or_value = matches!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls) | ReferenceKind::FunctionRef);
    if found.is_none() || r.language != Language::Dart || !call_or_value || !is_plain_identifier(&r.reference_name) {
        return found;
    }
    let name = r.reference_name.as_str();
    let Some(scopes) = file_scopes(&r.file_path, ctx, memo) else {
        return found;
    };
    let (Some(bound), Some(file)) = (scopes.names.get(name), memo.file(ctx, &r.file_path)) else {
        return found;
    };
    let index = usize::try_from(r.line).ok().and_then(|line| line.checked_sub(1));
    let Some((index, line)) = index.and_then(|index| file.lines.get(index).map(|line| (index, line))) else {
        return found;
    };
    let Some(column) = name_column(line, name, r.column) else {
        return found;
    };
    if is_member(&file.lines, index, &line[..column]) {
        return found;
    }
    let at = scopes.line_starts.get(index).copied().unwrap_or(0) + column;
    // Scopes nest, so the binding that starts last is the nearest one; of two that start together, the first.
    let mut nearest: Option<&Scope> = None;
    for scope in bound.iter().filter(|scope| scope.start <= at && at <= scope.end) {
        if nearest.is_none_or(|n| scope.start > n.start) {
            nearest = Some(scope);
        }
    }
    match nearest {
        Some(scope) if !scope.function => None,
        _ => found,
    }
}

/// Whether the name, `before` on line `index` of `lines` coming first, follows a dot: on its line, or, nothing but
/// blanks before it, ending the line before. That line loses a `//` comment the fork's crude way: from the first
/// `//`, even one in a string.
fn is_member(lines: &[String], index: usize, before: &str) -> bool {
    let ends_with_dot = |text: &str| text.trim_end_matches(is_js_space).ends_with('.');
    if ends_with_dot(before) {
        return true;
    }
    let previous = index.checked_sub(1).map_or("", |p| lines[p].as_str());
    before.chars().all(is_js_space) && ends_with_dot(previous.find("//").map_or(previous, |c| &previous[..c]))
}
