//! Real extract -> index/resolve -> Store outcomes for promoted untyped-receiver guesses.

use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, Node, NodeKind, ReferenceKind};
use fixture::Indexed;

fn method(index: &Indexed, file: &str, qualified: &str) -> Node {
    let nodes = index.store.nodes_by_file(file).unwrap();
    let mut found: Vec<_> = nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Method && node.qualified_name == qualified)
        .collect();
    assert_eq!(
        found.len(),
        1,
        "one extracted {qualified} in {file}: {nodes:?}"
    );
    found.pop().unwrap().clone()
}

fn assert_call(index: &Indexed, caller: &Node, target: &Node, confidence: f64) {
    let edges = index
        .store
        .edges_out(&caller.id, &[EdgeKind::Calls])
        .unwrap();
    assert_eq!(
        edges.len(),
        1,
        "one persisted call from {}: {edges:?}",
        caller.qualified_name
    );
    assert_eq!(edges[0].target, target.id);
    let metadata = edges[0].metadata.as_ref().unwrap();
    assert_eq!(metadata["resolvedBy"], "instance-method");
    assert_eq!(metadata["confidence"], confidence);
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_extracted_batch_objc_database_word_beats_competing_queue_selector", || {
        let file = "FMDatabaseQueue.m";
        let index = Indexed::new("untyped-o3-15408", &[
            (file, "@implementation FMDatabaseQueue\n- (FMDatabase *)database { return nil; }\n- (void)checkpoint:(id)x name:(id)y {\n[self.database checkpoint:x name:y];\n}\n@end\n"),
            ("FMDatabase.m", "@implementation FMDatabase\n- (void)checkpoint:(id)x name:(id)y {}\n@end\n"),
        ]);
        method(&index, file, "FMDatabaseQueue::database");
        let caller = method(&index, file, "FMDatabaseQueue::checkpoint:name:");
        let target = method(&index, "FMDatabase.m", "FMDatabase::checkpoint:name:");
        assert_call(&index, &caller, &target, 0.65);
    }),
    ("rit_extracted_batch_objc_protocol_ivar_tie_uses_earlier_same_file_method", || {
        let file = "FMTokenizers.m";
        let index = Indexed::new("untyped-o4-15408", &[
            (file, "@implementation FMSimpleTokenizer\n- (void)openTokenizerCursor:(id)x {}\n@end\n@implementation FMStopWordTokenizer\n{\nid<FMTokenizerDelegate> m_baseTokenizer;\n}\n- (void)openTokenizerCursor:(id)x {\n[m_baseTokenizer openTokenizerCursor:x];\n}\n@end\n"),
        ]);
        let caller = method(&index, file, "FMStopWordTokenizer::openTokenizerCursor:");
        let target = method(&index, file, "FMSimpleTokenizer::openTokenizerCursor:");
        assert_ne!(caller.id, target.id);
        assert_call(&index, &caller, &target, 0.65);
    }),
    ("rit_extracted_batch_swift_std_name_reaches_project_substring_extension", || {
        let index = Indexed::new(
            "untyped-s1-15408",
            &[
                (
                    "Decl.swift",
                    "extension Substring {\nfunc hasSuffix(_ suffix: String) -> Bool { true }\n}\n",
                ),
                ("Use.swift", "func run() {\nprefix.hasSuffix(\" .\")\n}\n"),
            ],
        );
        let caller = index.named("Use.swift", "run");
        assert_eq!(caller.kind, NodeKind::Function);
        let target = method(&index, "Decl.swift", "Substring::hasSuffix");
        assert_call(&index, &caller, &target, 0.7);
    }),
    ("rit_extracted_batch_objc_unrelated_lone_candidate_does_not_bind", || {
        let file = "Use.m";
        let index = Indexed::new(
            "untyped-decline-15408",
            &[
                (
                    file,
                    "@implementation Client\n- (void)run {\n[widget setX:nil y:nil];\n}\n@end\n",
                ),
                (
                    "Engine.m",
                    "@implementation Engine\n- (void)setX:(id)x y:(id)y {}\n@end\n",
                ),
            ],
        );
        let caller = method(&index, file, "Client::run");
        method(&index, "Engine.m", "Engine::setX:y:");
        let references = index
            .store
            .references_from_nodes(&[&caller.id], &[ReferenceKind::Edge(EdgeKind::Calls)])
            .unwrap();
        assert!(
            references
                .iter()
                .any(|reference| reference.reference_name == "widget.setX:y:" && reference.line == 3),
            "the untyped call must have been extracted: {references:?}"
        );
        let calls = index
            .store
            .edges_out(&caller.id, &[EdgeKind::Calls])
            .unwrap();
        assert!(
            calls.is_empty(),
            "the unrelated Engine method is not a target: {calls:?}"
        );
    }),
];
