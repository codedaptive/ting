// codechi:test rit
use super::ReferenceResolver;
use crate::test_support::{node_at, rust_project, swift_project};
use ::shared::{EdgeKind, UnresolvedReference};

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn resolved_calls_link_the_caller_to_the_qualifying_type() {
    for (ctx, file, call) in [
        (
            swift_project(&[(
                "A.swift",
                "struct Helper {\n    static func help() {}\n}\nfunc run() { Helper.help() }\n",
            )]),
            "A.swift",
            "Helper.help",
        ),
        (
            rust_project(&[(
                "src/lib.rs",
                "struct Limits;\nimpl Limits {\n    fn new() -> Self { Self } }\nfn run() { Limits::new(); }\n",
            )]),
            "src/lib.rs",
            "Limits::new",
        ),
    ] {
        let resolver = ReferenceResolver::new(&ctx);
        let caller = node_at(&ctx, file, 4);
        let result = resolver.resolve_all(&[UnresolvedReference {
            from_node_id: caller.id.clone(),
            reference_name: call.into(),
            reference_kind: EdgeKind::Calls.into(),
            line: 4,
            column: 0,
            file_path: None,
            language: None,
            candidates: None,
            row_id: None,
            ..Default::default()
        }]);
        let edges = resolver.type_qualified_call_edges(&result.resolved);
        assert_eq!(edges.len(), 1, "{call}");
        assert_eq!(edges[0].kind, EdgeKind::References, "{call}");
        assert_eq!(edges[0].source, caller.id, "{call}");
        assert_eq!(edges[0].target, node_at(&ctx, file, 1).id, "{call}");
    }
}
