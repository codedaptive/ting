use super::is_prerequisite;
use ::shared::{EdgeKind, ReferenceKind};

#[test]
fn prerequisite_kinds() {
    for (kind, expected) in [
        (EdgeKind::Imports.into(), true),
        (EdgeKind::Extends.into(), true),
        (EdgeKind::Implements.into(), true),
        (EdgeKind::Calls.into(), false),
        (EdgeKind::References.into(), false),
        (ReferenceKind::FunctionRef, false),
    ] {
        assert_eq!(is_prerequisite(&kind), expected, "{kind}");
    }
}
