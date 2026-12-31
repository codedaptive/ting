// codechi:test rit
//! Fork kotlin.ts:282-342 at 4fdda779, visitNode's property branch, through the walker. They run the whole walker,
//! so they are integration tests.

use super::KotlinExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::{EdgeKind, NodeKind, ReferenceKind, Visibility};

mod integration {
    use super::*;

    #[test]
    fn zit_an_object_property_is_a_node_owning_its_initializer_calls() {
        let result = extract_tree_sitter("O.kt", "object O {\n    private var hits = count()\n}\n", &KotlinExtractor);
        let hits = result.nodes.iter().find(|n| n.name == "hits").unwrap();
        assert_eq!((hits.kind, hits.visibility), (NodeKind::Variable, Some(Visibility::Private)));
        let call = result.unresolved_references.iter()
            .find(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name == "count")
            .unwrap();
        assert_eq!(call.from_node_id, hits.id);
    }

    #[test]
    fn zit_a_local_property_mints_no_node_and_its_call_belongs_to_the_function() {
        let result = extract_tree_sitter("f.kt", "fun f() {\n    val q = load()\n}\n", &KotlinExtractor);
        assert!(!result.nodes.iter().any(|n| n.name == "q"));
        let f = result.nodes.iter().find(|n| n.name == "f").unwrap();
        let call = result.unresolved_references.iter().find(|r| r.reference_name == "load").unwrap();
        assert_eq!(call.from_node_id, f.id);
    }
}
