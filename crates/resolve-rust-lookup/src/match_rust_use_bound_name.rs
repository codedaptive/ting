//! `match_rust_use_bound_name`: a bare Rust name as the scope around it binds it.

use crate::rust_path_target::rust_path_target;
use crate::rust_renamed_kinds::rust_renamed_kinds;
use resolve_rust_members::rust_scoped_key;
use resolve_rust_scope::rust_shadowing_local;
use resolve_rust_roots::rust_ref_offset;
use resolve_rust_items::rust_use_items_at;
use resolve_rust_items::rust_visible_use_at;
use resolve_scope_data::RustBindingKind;
use resolve_rust_context::RustCx;
use resolve_rust_context::rust_lines_of;
use resolve_base_text::rust_byte_column;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::ReferenceKind;

/// The path a `let` holds a function by (`let take = crate::other::take;`, a turbofish and spaces dropped), if its value
/// is a path.
fn held_path(init: &str) -> Option<String> {
    let mut held: String = init.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some(i) = held.find("::<").filter(|_| held.ends_with('>')) {
        held.truncate(i);
    }
    let valid = !held.is_empty()
        && held.split("::").all(|s| {
            s.bytes()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
                && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        });
    valid.then_some(held)
}

/// Whether the reference is written bare where it is: no method's name nor a path's segment, and a call's own name with
/// its arguments (or a turbofish) after it.
fn written_bare(line: &str, r: &UnresolvedRef, name: &str) -> bool {
    let column = rust_byte_column(line, r.column);
    let Some(before) = line.get(..column) else {
        return false;
    };
    let before = before.trim_end();
    if !line[column..].starts_with(name) || before.ends_with('.') || before.ends_with("::") {
        return false;
    }
    let after = line[column + name.len()..].trim_start();
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) {
        after.starts_with('(')
            || after
                .strip_prefix("::")
                .is_some_and(|a| a.trim_start().starts_with('<'))
    } else {
        !after.starts_with('.') && !after.starts_with("::")
    }
}

/// A bare Rust name as the scope around it binds it, which a match by its name cannot read (the fork's
/// `matchRustUseBoundName`). A call to a name a local binds there (a parameter, a `let`, a closure's parameter, nearer
/// than any `use` of the name) calls that local: `Some(None)`, unless a `let` holds a function by its path (serde's
/// `let test = test::<i8>;` is the `test` the name finds anyway: `None`; `let take = crate::other::take;` is other's).
/// A name a `use` renames (`use crate::util::take as consume; consume()`) is the item its path names, which no
/// declaration carries by that name, or nothing (a rename of a std item, of one the walk cannot follow). `None`
/// otherwise: the other strategies answer. An answer is remembered so the scope gate admits it.
pub fn match_rust_use_bound_name(
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<Option<ResolvedRef>> {
    let kinds = rust_renamed_kinds(r.reference_kind)?;
    let name = r.reference_name.as_str();
    let bare = !name.is_empty()
        && !name.as_bytes()[0].is_ascii_digit()
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
    if r.language != Language::Rust || !bare {
        return None;
    }
    let lines = rust_lines_of(&r.file_path, cx)?;
    let line = lines.get((r.line as usize).wrapping_sub(1))?;
    if !written_bare(line, r, name) {
        return None;
    }
    let offset = rust_ref_offset(r, cx);
    let visible = rust_visible_use_at(name, &r.file_path, offset, cx);
    let local = match r.reference_kind {
        ReferenceKind::Edge(EdgeKind::References) => None,
        _ => rust_shadowing_local(name, r, offset, visible.as_ref(), cx),
    };
    let target: Option<Node> = if let Some(local) = local {
        let held = (local.kind == RustBindingKind::Let)
            .then(|| local.init.as_deref().and_then(held_path))
            .flatten();
        let Some(held) = held else { return Some(None) };
        if held == name {
            return None;
        }
        let mut path = r.clone();
        path.reference_name = held.clone();
        held.contains("::")
            .then(|| rust_path_target(&path, cx))
            .flatten()
    } else {
        let visible = visible?;
        let renames = |segs: &Vec<String>| segs.last().is_some_and(|l| l != name);
        if !visible
            .paths
            .iter()
            .chain(&visible.std)
            .any(|p| renames(&p.segs))
        {
            return None;
        }
        if visible.paths.is_empty() {
            return Some(None);
        }
        let Some(ids) = rust_use_items_at(name, r, cx) else {
            return Some(None);
        };
        ids.iter()
            .filter_map(|id| cx.ctx.get_node_by_id(id))
            .find(|n| kinds(n.kind))
    };
    let Some(target) = target.filter(|t| kinds(t.kind)) else {
        return Some(None);
    };
    if let Ok(mut scoped) = cx.memo.scoped.lock() {
        scoped.insert(rust_scoped_key(r));
    }
    Some(Some(ResolvedRef::new(
        r,
        &target.id,
        0.9,
        ResolvedBy::Import,
    )))
}
