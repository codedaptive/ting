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
fn zut_swift_type_qualified_call_edges() {
    let file = "Types.swift";
    let ctx = swift_project(&[(file, SRC)]);
    let memo = SwiftMemo::default();
    let helper = node_at(&ctx, file, 1);
    let help = node_at(&ctx, file, 2);
    let c = node_at(&ctx, file, 6);
    for (name, kind, target, copies, expected) in [
        ("Helper.help", EdgeKind::Calls, &help.id, 1, 1),
        ("Helper.help", EdgeKind::Calls, &help.id, 2, 1),
        ("A.B.c", EdgeKind::Calls, &c.id, 1, 0),
        ("Self.x", EdgeKind::Calls, &help.id, 1, 0),
        ("JSONDecoder.decode", EdgeKind::Calls, &help.id, 1, 0),
        ("Helper.help", EdgeKind::References, &help.id, 1, 0),
    ] {
        let original = uref("f", name, kind.into(), "Caller.swift", Language::Swift, 1);
        let refs = vec![ResolvedRef::new(&original, target, 0.9, ResolvedBy::QualifiedName); copies];
        let edges = swift_type_qualified_call_edges(&refs, &ctx, &memo);
        assert_eq!(edges.len(), expected, "{name} {kind:?} x{copies}");
        for edge in edges {
            assert_eq!(edge.source, "f");
            assert_eq!(edge.kind, EdgeKind::References);
            assert_eq!(edge.target, helper.id);
        }
    }
}
