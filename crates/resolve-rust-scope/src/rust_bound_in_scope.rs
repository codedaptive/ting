//! `rust_bound_in_scope`: can a bare name mean another file's item, by what the file brings in?

use resolve_rust_members::is_rust_prelude_name;
use resolve_rust_roots::rust_use_can_reach;
use resolve_receiver_words::is_rust_module_item_kind;
use resolve_rust_items::rust_glob_scope;
use resolve_rust_items::rust_use_items_at;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;
use resolve_syntax::TYPE_MEMBER_KINDS;
use resolve_base_text::rust_byte_column;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Whether `line`, from `column` on, writes `name` bare (not after a `.`): a later link of a chain written across
/// lines (`Arg::new(…)\n.env(…)`) has no mention of it at all, and a method call `.env(…)` is no imported name.
fn writes_imported_name(line: &str, column: usize, name: &str) -> bool {
    let from = column.min(line.len());
    let Some(tail) = line.get(from..) else {
        return false;
    };
    let b = tail.as_bytes();
    let at = tail.match_indices(name).map(|(q, _)| q).find(|&q| {
        (q == 0 || !(is_word(b[q - 1]) || b[q - 1] == b'$'))
            && b.get(q + name.len()).is_none_or(|&c| !is_word(c))
    });
    at.is_some_and(|q| !line[..from + q].trim_end().ends_with('.'))
}

/// Whether the bare name `r` (in another file than `candidate`'s) can mean `candidate` (the last half of the fork's
/// `isRustNameInScope`). An item a `use` binds is one its path's crate can name and, where the project holds the
/// modules the path walks, the item of that module. A name the file imports from outside the project (`use
/// std::task::{Context, Poll}`) is that one, not tokio's `runtime::context::Context`. Another file's item is in scope
/// only through a `use` that binds it or a glob that brings it in; a member is reached through a value, never a `use`.
/// A prelude name (`Ok`, `Result`, `Box`) is the prelude's unless the file imports a project item of that name.
pub(crate) fn rust_bound_in_scope(
    candidate: &Node,
    r: &UnresolvedRef,
    cx: RustCx,
    line: Option<&str>,
) -> bool {
    let name = r.reference_name.as_str();
    let uses = rust_uses_of(&r.file_path, cx);
    let from = is_rust_module_item_kind(candidate.kind)
        .then(|| uses.bound_from.get(name))
        .flatten();
    if let Some(from) = from {
        if !rust_use_can_reach(from, candidate, r, cx) {
            return false;
        }
        if rust_use_items_at(name, r, cx).is_some_and(|ids| !ids.contains(&candidate.id)) {
            return false;
        }
    }
    let imported = uses.external.contains(name) && !uses.bound.contains(name);
    if imported
        && line.is_some_and(|l| writes_imported_name(l, rust_byte_column(l, r.column), name))
    {
        return false;
    }
    if is_rust_prelude_name(name) {
        return uses.names.contains(name) || rust_glob_scope(name, candidate, &uses, r, cx);
    }
    let member = TYPE_MEMBER_KINDS.contains(&candidate.kind);
    let unscoped = matches!(
        candidate.kind,
        NodeKind::File | NodeKind::Module | NodeKind::Namespace
    );
    if member || unscoped || r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports) {
        return true;
    }
    uses.bound.contains(name) || rust_glob_scope(name, candidate, &uses, r, cx)
}
