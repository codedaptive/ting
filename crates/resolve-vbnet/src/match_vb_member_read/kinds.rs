use super::*;

/// What a read through a type names: a value it holds or gives, an `Enum` case, a method, or a type nested in it (fork
/// `VB_READ_KINDS`, vbnet-receivers.ts:1418, with `VB_TYPE_LIKE_KINDS` at :742).
pub(super) const VB_READ_KINDS: [NodeKind; 11] = [
    NodeKind::Field,
    NodeKind::Property,
    NodeKind::Constant,
    NodeKind::Variable,
    NodeKind::EnumMember,
    NodeKind::Method,
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Interface,
    NodeKind::Enum,
    NodeKind::TypeAlias,
];
