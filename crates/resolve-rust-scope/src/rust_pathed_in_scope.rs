//! `rust_pathed_in_scope`: can a name written through a path mean this candidate?

use resolve_rust_impls::is_in_enclosing_rust_impl;
use crate::is_in_rust_inline_module::is_in_rust_inline_module;
use resolve_rust_members::is_rust_associated_item;
use resolve_rust_impls::is_rust_generic_param;
use crate::rust_qualified_self::rust_qualified_self;
use resolve_rust_impls::rust_trait_impl_header;
use resolve_rust_context::rust_dependency_crates;
use resolve_rust_context::rust_project_crates;
use resolve_rust_roots::rust_use_can_reach;
use resolve_rust_layout::rust_module_name;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;
use resolve_base_text::rust_byte_column;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

/// An associated item through a path: `Self::Err` in its impl, `<T as FromStr>::Err`; no module path names one (axum's
/// `std::error::Error` is std's, not its file's `impl IntoResponseParts`'s `type Error`). A qualified self reads as
/// its type: `<Self as Handler>::Future` is `Self::Future`, a generic's (`<L as Listener>::Io`) no impl's, and `<Ready
/// as Listener>::Io` that type's impl of that trait.
fn associated_in_scope(
    candidate: &Node,
    r: &UnresolvedRef,
    cx: RustCx,
    seg: &str,
    line: &str,
) -> bool {
    if seg == "Self" {
        return is_in_enclosing_rust_impl(candidate, r, cx);
    }
    if !seg.is_empty() {
        return false;
    }
    let Some((self_ty, trait_name)) =
        rust_qualified_self(line.get(..rust_byte_column(line, r.column)).unwrap_or(line))
    else {
        return true;
    };
    if self_ty == "Self" {
        return is_in_enclosing_rust_impl(candidate, r, cx);
    }
    if is_rust_generic_param(&self_ty, r, cx)
        || candidate.qualified_name != format!("{self_ty}::{}", candidate.name)
    {
        return false;
    }
    trait_name
        .is_none_or(|t| rust_trait_impl_header(candidate, cx).is_some_and(|h| h.trait_name == t))
}

/// Whether a name `r` writes through the path `prefix::seg::` on `line` can mean `candidate` (the `pathed` half of the
/// fork's `isRustNameInScope`). `crate::` / `self::` / `super::` and a project crate's name look it up relatively (a
/// project crate re-exports as `crate::` does: `clap::Command` is clap_builder's); a path from std or a crate the
/// manifests depend on is that crate's, in a namesake's file too (clap's `std::ffi::OsStr`, tokio's `mio::Interest`);
/// `io::Error` under `use std::io;` is std's; through a module a `use` binds, an item of a crate that `use`'s path can
/// reach; otherwise the module or type the path names, wherever it is written (gleam's `ast::Pattern` is `ast.rs`'s,
/// `Source::Record { … }` `Source`'s variant), the file's own items only from an inline `mod` of the file. `Self::Error`
/// in a signature is the impl's own associated type and `V::Value` a generic's, never a struct of that name.
pub(crate) fn rust_pathed_in_scope(
    candidate: &Node,
    r: &UnresolvedRef,
    cx: RustCx,
    (prefix, seg): (&[String], &str),
    line: &str,
) -> bool {
    let root = prefix.first().map_or(seg, |s| s.as_str());
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::References) && prefix.is_empty() {
        if seg == "Self" {
            return candidate.kind == NodeKind::TypeAlias
                && is_in_enclosing_rust_impl(candidate, r, cx);
        }
        if is_rust_generic_param(seg, r, cx) {
            return false;
        }
    }
    if is_rust_associated_item(candidate) {
        return associated_in_scope(candidate, r, cx, seg, line);
    }
    let project = rust_project_crates(cx);
    let uses = rust_uses_of(&r.file_path, cx);
    let foreign =
        matches!(root, "std" | "core" | "alloc") || rust_dependency_crates(cx).contains(root);
    if foreign && !project.contains(root) && !uses.bound.contains(root) {
        return false;
    }
    if matches!(seg, "" | "crate" | "self" | "super" | "Self") || project.contains(seg) {
        return true;
    }
    if uses.external.contains(seg) && !uses.bound.contains(seg) {
        return false;
    }
    if uses
        .bound_from
        .get(root)
        .is_some_and(|from| !rust_use_can_reach(from, candidate, r, cx))
    {
        return false;
    }
    rust_module_name(&candidate.file_path) == seg
        || candidate.file_path.contains(&format!("/{seg}/"))
        || candidate.qualified_name.split("::").any(|s| s == seg)
        || (candidate.file_path == r.file_path && is_in_rust_inline_module(candidate, seg, cx))
}
