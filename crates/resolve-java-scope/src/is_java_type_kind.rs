//! `is_java_type_kind`: the node kinds a Java type declaration has (fork `JAVA_TYPE_KINDS`, `name-matcher.ts:4987`).

use shared_model::NodeKind;

/// Whether `kind` declares a Java type for the bare-call scope. The fork's set also names `record`, which Tessera's
/// `NodeKind` does not have, so the set here is the fork's without it.
pub(crate) fn is_java_type_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class | NodeKind::Interface | NodeKind::Enum | NodeKind::Struct | NodeKind::Trait
    )
}
