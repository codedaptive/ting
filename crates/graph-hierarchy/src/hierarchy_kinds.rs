//! `HIERARCHY_KINDS`: the node kinds that can sit in a type hierarchy.

use ::shared_model::NodeKind;

/// Kinds that can have supertypes or subtypes. `type_alias` is in on purpose: TypeScript's `interface A extends B`
/// and Rust's associated types both land there, and an alias with subtypes is a real hierarchy. `enum` is in for
/// Java, Kotlin and Swift, where an enum implements interfaces.
pub const HIERARCHY_KINDS: [NodeKind; 8] = [
    NodeKind::Class,
    NodeKind::Interface,
    NodeKind::Struct,
    NodeKind::Trait,
    NodeKind::Protocol,
    NodeKind::Enum,
    NodeKind::TypeAlias,
    NodeKind::Union,
];
