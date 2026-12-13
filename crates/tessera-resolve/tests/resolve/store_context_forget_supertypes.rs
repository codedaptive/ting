//! `StoreContext::forget_supertypes`: a remembered supertype answer outlives a store write until it is forgotten,
//! and only the named nodes' answers go. These integration tests join resolve's StoreContext with the real store,
//! including its generation contract (pinned fork resolution/index.ts:436-443, :1106-1145).

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::TempStore;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::UnresolvedReference;
use ::store::StoreBatch;

fn class(id: &str) -> Node {
    node(id, NodeKind::Class, id, id, "a.swift", Language::Swift, 1)
}

fn extends(source: &str, target: &str) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Extends,
        metadata: None,
        line: Some(1),
        column: Some(0),
        provenance: None,
    }
}

fn supertype_reference(from: &str, name: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: EdgeKind::Extends.into(),
        line: 1,
        column: 0,
        file_path: Some("a.swift".into()),
        language: Some(Language::Swift),
        candidates: None,
        row_id: None,
    }
}

fn ids(nodes: Vec<Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id).collect()
}

pub(crate) mod generation;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_supertype_answer_is_read_again_once_forgotten", || {
        let t = TempStore::new("forget-supertypes");
        let nodes = [class("A"), class("B"), class("C")];
        let batch = StoreBatch {
            nodes: &nodes,
            ..StoreBatch::default()
        };
        t.store.write_batch(&batch).expect("write the nodes");
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.get_supertype_nodes("A").is_empty());
        assert!(ctx.get_supertype_nodes("C").is_empty());
        assert!(ctx.get_unresolved_supertype_names("A").is_empty());
        let edges = [extends("A", "B"), extends("C", "B")];
        let refs = [supertype_reference("A", "Missing")];
        let batch = StoreBatch {
            edges: &edges,
            references: &refs,
            ..StoreBatch::default()
        };
        t.store.write_batch(&batch).expect("write the edges");
        assert!(
            ctx.get_supertype_nodes("A").is_empty(),
            "the remembered answer"
        );
        assert!(
            ctx.get_unresolved_supertype_names("A").is_empty(),
            "the remembered answer"
        );
        ctx.forget_supertypes(["A"]);
        assert_eq!(ids(ctx.get_supertype_nodes("A")), ["B"]);
        assert_eq!(ctx.get_unresolved_supertype_names("A"), ["Missing"]);
        assert!(
            ctx.get_supertype_nodes("C").is_empty(),
            "C was not forgotten"
        );
    }),
];
