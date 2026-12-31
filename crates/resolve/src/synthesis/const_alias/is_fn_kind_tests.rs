// codechi:test rit
use super::is_fn_kind::is_fn_kind;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork 4fdda779 src/resolution/synth-utils.ts:9.
#[test]
fn function_kinds() {
    for (kind, expected) in [
        (NodeKind::Method, true),
        (NodeKind::Function, true),
        (NodeKind::Component, true),
        (NodeKind::Constant, false),
        (NodeKind::Variable, false),
        (NodeKind::Class, false),
    ] {
        let n = node("id", kind, "name", "name", "a.ts", Language::Typescript, 1);
        assert_eq!(is_fn_kind(&n), expected, "{kind:?}");
    }
}
