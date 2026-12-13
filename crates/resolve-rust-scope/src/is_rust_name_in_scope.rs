//! `is_rust_name_in_scope`: can a bare Rust name mean this candidate where it is written?

use crate::declares_rust_variant::declares_rust_variant;
use resolve_rust_members::is_rust_assoc_binding;
use resolve_rust_members::is_rust_associated_item;
use crate::is_rust_included_item::is_rust_included_item;
use crate::rust_bound_in_scope::rust_bound_in_scope;
use crate::rust_line_path::rust_line_path;
use crate::rust_pathed_in_scope::rust_pathed_in_scope;
use resolve_rust_members::rust_scoped_key;
use crate::rust_variant_in_scope::rust_variant_in_scope;
use resolve_rust_items::is_rust_item_visible_from;
use resolve_receiver_words::is_rust_module_item_kind;
use resolve_rust_roots::rust_ref_offset;
use resolve_rust_items::rust_use_items_at;
use resolve_rust_items::rust_visible_use_at;
use resolve_rust_context::RustCx;
use resolve_rust_context::rust_lines_of;
use resolve_base_text::rust_byte_column;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

/// The variant a type read names right after the name (`Mode::A`, `Self::A` in an impl), when it is one: an upper-case
/// segment after `::`.
fn variant_read(at: &str, name: &str, via_self: bool) -> Option<String> {
    let bare = at.starts_with(name)
        && !at[name.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
    if !via_self && !bare {
        return None;
    }
    let word_end = at
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(at.len());
    let rest = at[word_end..].trim_start().strip_prefix("::")?.trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    (word_end > 0 && rest.starts_with(|c: char| c.is_ascii_uppercase()))
        .then(|| rest[..end].to_string())
}

/// Whether a bare Rust name can mean `candidate` (the fork's `isRustNameInScope`), the scope filter of exact-name
/// matching and the gate of every answer. A private item is out of scope outside its module. A trait's associated type
/// bound in its arguments (`Iterator<Item = &str>`) is that trait's: no node. A variant read (`Mode::A`, `Self::A`)
/// names only an enum that declares the variant. A name written through a path is what the path names
/// (`rust_pathed_in_scope`). Bare, an associated item is never named; a variant only through a `use`
/// (`rust_variant_in_scope`); the file's own item unless a `use` in the block around the reference shadows it; another
/// file's by what the file brings in (`rust_bound_in_scope`), or, private or not and with no `use` shadowing check,
/// when the file pastes it in with `include!("…")` (`is_rust_included_item`). A reference `match_rust_use_bound_name`
/// answered from its scope needs no other look.
pub fn is_rust_name_in_scope(candidate: &Node, r: &UnresolvedRef, cx: RustCx) -> bool {
    if cx
        .memo
        .scoped
        .lock()
        .is_ok_and(|s| s.contains(&rust_scoped_key(r)))
    {
        return true;
    }
    if !is_rust_item_visible_from(candidate, r, cx) && !is_rust_included_item(candidate, r, cx) {
        return false;
    }
    let name = r.reference_name.as_str();
    let lines = rust_lines_of(&r.file_path, cx);
    let line = lines
        .as_ref()
        .and_then(|l| l.get((r.line as usize).wrapping_sub(1)))
        .map(|l| l.as_str());
    let column = line.map_or(r.column as usize, |l| rust_byte_column(l, r.column));
    let references = r.reference_kind == ReferenceKind::Edge(EdgeKind::References);
    if references && line.is_some_and(|l| is_rust_assoc_binding(l, column, name)) {
        return false;
    }
    let at = line.and_then(|l| l.get(column..)).unwrap_or_default();
    let type_read = references && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
    let after_self = at
        .strip_prefix("Self")
        .is_some_and(|rest| rest.trim_start().starts_with("::"));
    let via_self = type_read && name != "Self" && after_self;
    if let Some(variant) = type_read
        .then(|| variant_read(at, name, via_self))
        .flatten()
    {
        if !declares_rust_variant(candidate, &variant, cx) {
            return false;
        }
    }
    let pathed = line
        .filter(|_| !via_self)
        .and_then(|l| rust_line_path(l, column, name));
    if let (Some((prefix, seg)), Some(l)) = (pathed, line) {
        return rust_pathed_in_scope(candidate, r, cx, (&prefix, &seg), l);
    }
    if is_rust_associated_item(candidate) {
        return false;
    }
    if candidate.kind == NodeKind::EnumMember {
        return rust_variant_in_scope(candidate, r, cx);
    }
    if candidate.file_path == r.file_path {
        if candidate.qualified_name != name || !is_rust_module_item_kind(candidate.kind) {
            return true;
        }
        let visible = rust_visible_use_at(name, &r.file_path, rust_ref_offset(r, cx), cx);
        return visible.is_none_or(|v| v.block.is_none())
            || rust_use_items_at(name, r, cx).is_none_or(|ids| ids.contains(&candidate.id));
    }
    rust_bound_in_scope(candidate, r, cx, line) || is_rust_included_item(candidate, r, cx)
}
