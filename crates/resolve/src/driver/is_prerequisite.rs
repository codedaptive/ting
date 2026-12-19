use ::shared::{EdgeKind, ReferenceKind};

pub(crate) fn is_prerequisite(kind: &ReferenceKind) -> bool {
    matches!(
        kind,
        ReferenceKind::Edge(EdgeKind::Imports | EdgeKind::Extends | EdgeKind::Implements)
    )
}
