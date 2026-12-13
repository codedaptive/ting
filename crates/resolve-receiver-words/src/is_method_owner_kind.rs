//! `is_method_owner_kind`: can a node own methods a call names through it?

use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// A class, struct, union or interface, or a Scala `object` (fork `isMethodOwnerKind`). Narrower than
/// `match_class_method`'s owner test, which also takes a trait.
pub fn is_method_owner_kind(n: &Node) -> bool {
    matches!(
        n.kind,
        NodeKind::Class | NodeKind::Struct | NodeKind::Union | NodeKind::Interface
    ) || (n.language == Language::Scala && n.kind == NodeKind::Module)
}
