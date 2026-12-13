//! `SCALA_MEMBER_KINDS`: the node kinds a member of a Scala type is extracted as.

use shared_model::NodeKind;

/// Fork `SCALA_MEMBER_KINDS` (`name-matcher.ts:7660`): method, field, property, variable, constant.
pub(crate) const SCALA_MEMBER_KINDS: [NodeKind; 5] = [
    NodeKind::Method,
    NodeKind::Field,
    NodeKind::Property,
    NodeKind::Variable,
    NodeKind::Constant,
];
