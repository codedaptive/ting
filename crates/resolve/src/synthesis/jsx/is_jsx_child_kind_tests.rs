// codechi:test zut
use ::shared::NodeKind;

use super::is_jsx_child_kind::is_jsx_child_kind;

#[test]
fn components_functions_and_classes_are_child_kinds() {
    // 4fdda779 callback-synthesizer.ts:2034: `['component', 'function', 'class']`.
    for kind in [NodeKind::Component, NodeKind::Function, NodeKind::Class] {
        assert!(is_jsx_child_kind(kind), "{kind:?}");
    }
    for kind in [NodeKind::Interface, NodeKind::Method, NodeKind::Variable, NodeKind::TypeAlias] {
        assert!(!is_jsx_child_kind(kind), "{kind:?}");
    }
}
