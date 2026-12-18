// codechi:test rit
use super::{swift_type_qualified_call_edges, SwiftMemo};
use crate::test_support::{node_at, swift_project};
use ::resolve_base::test_support::uref;
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language};

const SRC: &str = "struct Helper {
    static func help() {}
}
struct A {
    struct B {
        static func c() {}
    }
}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn zut_swift_type_qualified_call_edges() {
    let file = "Types.swift";
    let ctx = swift_project(&[(file, SRC)]);
    let memo = SwiftMemo::default();
    let helper = node_at(&ctx, file, 1);
    let help = node_at(&ctx, file, 2);
    let b = node_at(&ctx, file, 5);
    let c = node_at(&ctx, file, 6);
    for (name, kind, target, copies, expected) in [
        ("Helper.help", EdgeKind::Calls, &help.id, 1, Some(&helper.id)),
        ("Helper.help", EdgeKind::Calls, &help.id, 2, Some(&helper.id)),
        ("A.B.c", EdgeKind::Calls, &c.id, 1, Some(&b.id)),
        ("Self.x", EdgeKind::Calls, &help.id, 1, None),
        ("JSONDecoder.decode", EdgeKind::Calls, &help.id, 1, None),
        ("Helper.help", EdgeKind::References, &help.id, 1, None),
    ] {
        let original = uref("f", name, kind.into(), "Caller.swift", Language::Swift, 1);
        let refs = vec![ResolvedRef::new(&original, target, 0.9, ResolvedBy::QualifiedName); copies];
        let edges = swift_type_qualified_call_edges(&refs, &ctx, &memo);
        assert_eq!(edges.len(), usize::from(expected.is_some()), "{name} {kind:?} x{copies}");
        for edge in edges {
            assert_eq!(edge.source, "f");
            assert_eq!(edge.kind, EdgeKind::References);
            assert_eq!(Some(&edge.target), expected);
        }
    }
}
