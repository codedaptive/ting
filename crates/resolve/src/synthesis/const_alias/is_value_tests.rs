// codechi:test rit
use super::is_value::is_value;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork 4fdda779 src/resolution/const-alias-synthesizer.ts:230.
#[test]
fn value_kinds() {
    for (kind, expected) in [
        (NodeKind::Constant, true),
        (NodeKind::Variable, true),
        (NodeKind::Function, false),
        (NodeKind::Method, false),
        (NodeKind::Class, false),
    ] {
        let n = node("id", kind, "name", "name", "a.ts", Language::Typescript, 1);
        assert_eq!(is_value(&n), expected, "{kind:?}");
    }
}
