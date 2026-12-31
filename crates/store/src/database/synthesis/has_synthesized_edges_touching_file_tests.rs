// codechi:test zit
mod integration {
    use ::shared::EdgeKind;
    use serde_json::{json, Value};

    use crate::database::test_store::{edge, node, writer};
    use crate::database::{Store, StoreBatch};
    use crate::test_dir::TestDir;

    fn synthesis_edge_store(label: &str, metadata: Value) -> (TestDir, Store) {
        let (dir, store) = writer(label);
        let nodes = [node("s", "source", "src/source.rs", 1), node("t", "target", "src/target.rs", 1)];
        let mut relationship = edge("s", "t", EdgeKind::Calls, Some(1));
        relationship.metadata = Some(metadata.as_object().unwrap().clone());
        store.write_batch(&StoreBatch { nodes: &nodes, edges: &[relationship], ..StoreBatch::default() }).unwrap();
        (dir, store)
    }

    #[test]
    fn zit_synthesis_touch_detects_a_source_file() {
        let (_dir, store) = synthesis_edge_store("synthesis-source", json!({"synthesizedBy":"x"}));
        assert!(store.has_synthesized_edges_touching_file("src/source.rs").unwrap());
    }

    #[test]
    fn zit_synthesis_touch_detects_a_target_file() {
        let (_dir, store) = synthesis_edge_store("synthesis-target", json!({"synthesizedBy":"x"}));
        assert!(store.has_synthesized_edges_touching_file("src/target.rs").unwrap());
    }

    #[test]
    fn zit_synthesis_touch_detects_a_registration_site_in_a_third_file() {
        let (_dir, store) = synthesis_edge_store("synthesis-site", json!({"synthesizedBy":"callback", "registeredAt":"src/wire.rs:12"}));
        assert!(store.has_synthesized_edges_touching_file("src/wire.rs").unwrap());
    }

    #[test]
    fn zit_synthesis_touch_rejects_registration_sites_with_a_longer_file_name() {
        for site in ["src/wire.rs.bak:1", "src/wire.rsx:3"] {
            let (_dir, store) = synthesis_edge_store("synthesis-site-prefix", json!({"synthesizedBy":"callback", "registeredAt":site}));
            assert!(!store.has_synthesized_edges_touching_file("src/wire.rs").unwrap(), "{site}");
        }
    }

    #[test]
    fn zit_synthesis_touch_rejects_numeric_registration_sites() {
        let (_dir, store) = synthesis_edge_store("synthesis-site-number", json!({"synthesizedBy":"callback", "registeredAt":12}));
        assert!(!store.has_synthesized_edges_touching_file("src/wire.rs").unwrap());
    }

    #[test]
    fn zit_synthesis_touch_ignores_non_synthesized_edges() {
        let (_dir, store) = synthesis_edge_store("synthesis-ordinary", json!({"synthesizedBy":null, "registeredAt":"src/wire.rs:12"}));
        assert!(!store.has_synthesized_edges_touching_file("src/source.rs").unwrap());
        assert!(!store.has_synthesized_edges_touching_file("src/target.rs").unwrap());
        assert!(!store.has_synthesized_edges_touching_file("src/wire.rs").unwrap());
    }

    #[test]
    fn zit_synthesis_touch_sees_a_new_edge_after_a_cached_miss() {
        let (_dir, store) = synthesis_edge_store("synthesis-revision", json!({}));
        assert!(!store.has_synthesized_edges_touching_file("src/source.rs").unwrap());
        let mut added = edge("s", "t", EdgeKind::Calls, Some(2));
        added.metadata = json!({"synthesizedBy":"callback"}).as_object().cloned();
        store.write_batch(&StoreBatch { edges: &[added], ..Default::default() }).unwrap();
        assert!(store.has_synthesized_edges_touching_file("src/source.rs").unwrap());
    }
}
