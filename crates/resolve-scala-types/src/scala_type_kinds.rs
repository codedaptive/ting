//! `SCALA_TYPE_KINDS`: the node kinds a Scala type declaration is extracted as.

use shared_model::NodeKind;

/// Fork `SCALA_TYPE_KINDS` (`name-matcher.ts:7659`): class, trait, interface, enum, struct, module, namespace.
pub const SCALA_TYPE_KINDS: [NodeKind; 7] = [
    NodeKind::Class,
    NodeKind::Trait,
    NodeKind::Interface,
    NodeKind::Enum,
    NodeKind::Struct,
    NodeKind::Module,
    NodeKind::Namespace,
];
