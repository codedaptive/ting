//! `objc_declared_type_pool`: the declarations an Objective-C declared-type reference may name, best first.

use crate::is_objc_declared_type_ref::is_objc_declared_type_ref;
use resolve_visibility::is_c_source_file;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// What an Objective-C struct's member or an alias can be declared with (fork `OBJC_DECLARED_TYPE_KINDS`,
/// `name-matcher.ts:2738`).
fn is_declared_type_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class
            | NodeKind::Protocol
            | NodeKind::Struct
            | NodeKind::Union
            | NodeKind::Enum
            | NodeKind::TypeAlias
    )
}

/// For an Objective-C declared-type reference (`is_objc_declared_type_ref`), the candidates of a declared-type kind
/// (fork filter, `name-matcher.ts:14584`), ranked as the fork's `objcTypeDeclarations` (`:2756-2760`, used at
/// `:14693`): the ones in the type's own header (`<name>.h`), else those the file can see (its own, or any outside a
/// C-family source file), else all of that kind. A class has a node per `@implementation` and category, and the one
/// in another source file is the least of them. Order is kept. Any other reference's `nodes` come back unchanged.
pub fn objc_declared_type_pool(r: &UnresolvedRef, nodes: Vec<Node>) -> Vec<Node> {
    if !is_objc_declared_type_ref(r) {
        return nodes;
    }
    let typed: Vec<Node> = nodes
        .into_iter()
        .filter(|n| is_declared_type_kind(n.kind))
        .collect();
    let visible: Vec<Node> = typed
        .iter()
        .filter(|n| n.file_path == r.file_path || !is_c_source_file(&n.file_path))
        .cloned()
        .collect();
    let header = format!("{}.h", r.reference_name);
    let own: Vec<Node> = visible
        .iter()
        .filter(|n| n.file_path == header || n.file_path.ends_with(&format!("/{header}")))
        .cloned()
        .collect();
    if !own.is_empty() {
        own
    } else if !visible.is_empty() {
        visible
    } else {
        typed
    }
}
