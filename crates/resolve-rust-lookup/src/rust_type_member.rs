//! `rust_type_member`: the associated item a `Type::member` path reaches.

use resolve_rust_context::is_rust_trait_impl_method;
use resolve_rust_cargo::rust_crate_dir_of;
use resolve_rust_context::rust_crate_graph_of;
use resolve_rust_items::rust_enum_variants;
use crate::rust_impl_self_items::rust_impl_self_items;
use resolve_rust_context::RustCx;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// Kinds a type's associated item is extracted as: an impl's functions, a `const`, a variant (name-matcher.ts:11260-11261).
fn is_member_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Method | NodeKind::Function | NodeKind::Variable | NodeKind::Constant | NodeKind::EnumMember
    )
}

/// Whether `n` is written within `ty`: a trait's own declaration inside the trait's lines; any other type's item in an
/// `impl` whose header names that type itself (rust_impl_self_items), so not a namesake type's (name-matcher.ts:11287-11293).
fn is_within(n: &Node, ty: &Node, cx: RustCx) -> bool {
    if ty.kind == NodeKind::Trait {
        return n.file_path == ty.file_path && n.start_line >= ty.start_line && n.start_line <= ty.end_line.max(ty.start_line);
    }
    rust_impl_self_items(n, cx).is_some_and(|items| items.iter().any(|i| i.id == ty.id))
}

/// The associated item `member` of the Rust type `ty`, as `Type::member` reaches it (the fork's `rustTypeMember`,
/// name-matcher.ts:11265-11302): an enum's variant; else the type's own (inherent) function or `const`, a trait impl's
/// only when it is the one item of that name, or a trait's own declared method; the one in the type's file first. An
/// impl of the type is written in the type's crate and its header names the type itself, so a namesake type's impl is
/// never it. `None` for a type alias, a non-Rust node, or when no item of the type has that name.
pub(crate) fn rust_type_member(ty: &Node, member: &str, cx: RustCx) -> Option<Node> {
    // name-matcher.ts:11276: a struct, enum, union or trait, never a type alias.
    if ty.language != Language::Rust || !matches!(ty.kind, NodeKind::Struct | NodeKind::Enum | NodeKind::Union | NodeKind::Trait) {
        return None;
    }
    // name-matcher.ts:11283: an enum's variant first.
    if ty.kind == NodeKind::Enum {
        if let Some(v) = rust_enum_variants(ty, member, cx).into_iter().next() {
            return Some(v);
        }
    }
    // name-matcher.ts:11285-11295: the type's items of that name, in its crate.
    let graph = rust_crate_graph_of(cx);
    let krate = rust_crate_dir_of(&ty.file_path, &graph);
    let qualified = format!("{}::{member}", ty.name);
    let all: Vec<Node> = cx
        .ctx
        .get_nodes_by_name(member)
        .into_iter()
        .filter(|n| n.language == Language::Rust && is_member_kind(n.kind) && n.qualified_name == qualified)
        .filter(|n| rust_crate_dir_of(&n.file_path, &graph) == krate && is_within(n, ty, cx))
        .collect();
    // name-matcher.ts:11296-11298: the inherent ones; else the lone one; the type's file first.
    let inherent: Vec<&Node> = all.iter().filter(|n| !is_rust_trait_impl_method(n, cx)).collect();
    let pool = if !inherent.is_empty() {
        inherent
    } else if all.len() == 1 {
        all.iter().collect()
    } else {
        Vec::new()
    };
    pool.iter().find(|n| n.file_path == ty.file_path).or(pool.first()).map(|n| (*n).clone())
}
