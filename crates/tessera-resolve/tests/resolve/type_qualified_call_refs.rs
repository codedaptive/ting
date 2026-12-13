use crate::support::e2e::Graph;
use ::shared_model::{EdgeKind, NodeKind};

fn assert_type_qualified_call(
    g: &Graph,
    file: &str,
    caller: &str,
    type_name: &str,
    type_kind: NodeKind,
    member: &str,
) {
    let from = g.node_in(file, caller);
    let target = g.node_in(file, type_name);
    let method = g.node_in(file, member);
    assert_eq!(target.kind, type_kind);
    assert!(g
        .out_of(|n| n.id == from.id, &[EdgeKind::Calls])
        .iter()
        .any(|(_, n)| n.id == method.id));
    let references: Vec<_> = g
        .out_of(|n| n.id == from.id, &[EdgeKind::References])
        .into_iter()
        .filter(|(_, n)| n.id == target.id)
        .map(|(edge, _)| {
            let metadata = edge.metadata.as_ref();
            (
                metadata.and_then(|m| m.get("resolvedBy")).and_then(|v| v.as_str()),
                metadata.and_then(|m| m.get("confidence")).and_then(|v| v.as_f64()),
            )
        })
        .collect();
    assert_eq!(references, [(Some("type-qualified-call"), Some(0.8))]);
}

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_swift_type_qualified_call_references_type_and_calls_member", || {
        let g = Graph::index(&[(
            "Sources/App/Use.swift",
            "struct Helper {\n    static func help() {}\n}\nenum Use {\n    static func run() { Helper.help() }\n}\n",
        )]);
        assert_type_qualified_call(&g, "Sources/App/Use.swift", "run", "Helper", NodeKind::Struct, "help");
    }),
    ("zit_rust_type_qualified_call_references_type_and_calls_member", || {
        let g = Graph::index(&[(
            "src/lib.rs",
            "pub struct Limits;\nimpl Limits {\n    pub fn new() -> Self { Limits }\n}\npub fn make() { let _ = Limits::new(); }\n",
        )]);
        assert_type_qualified_call(&g, "src/lib.rs", "make", "Limits", NodeKind::Struct, "new");
    }),
    ("zit_python_type_qualified_call_references_type_and_calls_member", || {
        let g = Graph::index(&[(
            "app.py",
            "class Helper:\n    @staticmethod\n    def help():\n        pass\n\ndef run():\n    Helper.help()\n",
        )]);
        assert_type_qualified_call(&g, "app.py", "run", "Helper", NodeKind::Class, "help");
    }),
];
