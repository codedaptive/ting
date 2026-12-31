// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use shared::{EdgeKind, ReferenceKind};
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::layer_file::{EdgeOverride, LayerFileReads, LayerFileWrites, NodePair, OverrideCause, ReferenceOverride};
    use crate::{EdgeKey, EdgeReads, FileWrites, HideCauses, LayeredStore, ReferenceKey, ReferenceReads, StoreBatch, SynthesisWrites};

    #[test]
    fn zit_return_paths_to_base_restores_rewritten_path_and_keeps_other_held_path() {
        let (dir, base) = writer("return-rewritten");
        base.write_batch(&StoreBatch {
            files: &[file("p", "base-p"), file("r", "base-r")],
            nodes: &[node("bp", "base", "p", 1), node("br", "other", "r", 1)],
            edges: &[edge("bp", "br", EdgeKind::Calls, Some(1)), edge("br", "bp", EdgeKind::Calls, Some(2))],
            references: &[reference("bp", "base-ref", "p")],
        }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        let hidden = EdgeKey::from(&edge("br", "bp", EdgeKind::Calls, Some(2)));
        handle.delete_edges_by_key(std::slice::from_ref(&hidden), &HideCauses::from([(hidden.clone(), BTreeSet::from([OverrideCause::Name("base".into())]))])).unwrap();
        handle.write_batch(&StoreBatch {
            files: &[file("p", "layer-p"), file("q", "layer-q")],
            nodes: &[node("lp", "layer", "p", 1), node("lq", "keep", "q", 1)],
            edges: &[edge("lp", "br", EdgeKind::Calls, Some(3)), edge("lq", "lp", EdgeKind::Calls, Some(4)), edge("lq", "bp", EdgeKind::Calls, Some(5))],
            references: &[reference("lp", "layer-ref", "p")],
        }).unwrap();
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["p".into(), "q".into()]));
        assert_eq!(handle.file_by_path("p").unwrap().unwrap().content_hash, "layer-p");

        handle.return_paths_to_base(&["p"]).unwrap();

        assert_eq!(handle.file_by_path("p").unwrap().unwrap().content_hash, "base-p");
        assert_eq!(handle.nodes_by_file("p").unwrap().iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["bp"]);
        assert_eq!(handle.edges_out("bp", &[]).unwrap().iter().map(|e| e.target.as_str()).collect::<Vec<_>>(), ["br"]);
        assert!(handle.edges_out("lp", &[]).unwrap().is_empty());
        assert_eq!(handle.references_from("bp", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["base-ref"]);
        assert!(handle.references_from("lp", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().is_empty());
        assert_eq!(handle.edges_into(&["bp"], &[]).unwrap().iter().map(|e| e.source.as_str()).collect::<Vec<_>>(), ["br", "lq"]);
        assert!(handle.edges_into(&["lp"], &[]).unwrap().is_empty());
        assert_eq!(handle.file_by_path("q").unwrap().unwrap().content_hash, "layer-q");
        assert_eq!(handle.nodes_by_file("q").unwrap().iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["lq"]);
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["q".into()]));
    }

    #[test]
    fn zit_return_paths_to_base_keeps_other_path_own_edge() {
        let (dir, base) = writer("return-keeps-own-edge");
        let call = edge("a", "b", EdgeKind::Calls, Some(7));
        base.write_batch(&StoreBatch {
            files: &[file("p", "base-p"), file("q", "base-q")],
            nodes: &[node("b", "target", "p", 1), node("a", "source", "q", 1)],
            edges: &[call.clone()],
            ..Default::default()
        }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        handle.write_batch(&StoreBatch {
            files: &[file("p", "layer-p")],
            nodes: &[node("other", "other", "p", 1)],
            ..Default::default()
        }).unwrap();
        handle.replace_edge_overrides(&[EdgeOverride {
            hidden: EdgeKey::from(&call),
            causes: BTreeSet::from([OverrideCause::UnpairedNode("b".into())]),
        }]).unwrap();
        handle.write_batch(&StoreBatch {
            files: &[file("q", "layer-q")],
            nodes: &[node("a", "source", "q", 1)],
            edges: &[call.clone()],
            ..Default::default()
        }).unwrap();
        assert_eq!(handle.edges_out("a", &[]).unwrap(), [call.clone()]);

        handle.return_paths_to_base(&["p"]).unwrap();

        let incoming = handle.edges_into(&["b"], &[]).unwrap();
        let outgoing = handle.edges_out("a", &[]).unwrap();
        assert_eq!(handle.drop_own_edges(&[EdgeKey::from(&call)]).unwrap(), 1);
        assert_eq!(incoming, [call.clone()]);
        assert_eq!(outgoing, [call]);
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["q".into()]));
    }

    #[test]
    fn zit_return_paths_to_base_reopens_base_edge_into_held_path() {
        let (dir, base) = writer("return-held-target");
        let stamped = |target: &str, name: &str, line| shared::Edge {
            metadata: serde_json::json!({"refName": name}).as_object().cloned(),
            ..edge("bp", target, EdgeKind::Calls, Some(line))
        };
        base.write_batch(&StoreBatch {
            files: &[file("p", "base-p"), file("q", "base-q"), file("r", "base-r")],
            nodes: &[node("bp", "caller", "p", 1), node("bq", "target", "q", 1), node("br", "other", "r", 1)],
            edges: &[
                stamped("bq", "target", 7),
                edge("bp", "bq", EdgeKind::Calls, Some(8)),
                stamped("br", "other", 9),
            ],
            ..Default::default()
        }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        handle.write_batch(&StoreBatch {
            files: &[file("p", "layer-p"), file("q", "layer-q")],
            nodes: &[node("lp", "caller", "p", 1), node("lq", "renamed", "q", 1)],
            ..Default::default()
        }).unwrap();

        handle.return_paths_to_base(&["p"]).unwrap();

        let calls = ReferenceKind::Edge(EdgeKind::Calls);
        let pending = handle.references_from("bp", &[calls]).unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].reference_name, "target");
        assert_eq!(pending[0].reference_kind, calls);
        assert_eq!(pending[0].line, 7);
        assert_eq!(pending[0].file_path.as_deref(), Some("p"));
        assert_eq!(handle.edges_out("bp", &[]).unwrap().iter().map(|e| e.target.as_str()).collect::<Vec<_>>(), ["br"]);
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["q".into()]));
        let cause = OverrideCause::UnpairedNode("bq".into());
        let mut hidden = vec![
            EdgeKey::from(&stamped("bq", "target", 7)),
            EdgeKey::from(&edge("bp", "bq", EdgeKind::Calls, Some(8))),
        ];
        hidden.sort_by(|a, b| (a.line, a.col).cmp(&(b.line, b.col)));
        let mut overrides = handle.edge_overrides().unwrap();
        overrides.sort_by(|a, b| (a.hidden.line, a.hidden.col).cmp(&(b.hidden.line, b.hidden.col)));
        assert_eq!(overrides, hidden.iter().map(|key| EdgeOverride {
            hidden: key.clone(), causes: BTreeSet::from([cause.clone()]),
        }).collect::<Vec<_>>());
        assert_eq!(handle.drop_override_causes(&[cause]).unwrap(), 2);
        assert!(handle.edge_overrides().unwrap().is_empty());
    }

    #[test]
    fn zit_return_paths_to_base_removes_pairs_of_returned_nodes() {
        let (dir, base) = writer("return-pairs");
        base.write_batch(&StoreBatch {
            files: &[file("p", "base-p"), file("q", "base-q")],
            nodes: &[node("bp", "p", "p", 1), node("bq", "q", "q", 1)],
            ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.write_batch(&StoreBatch {
            files: &[file("p", "layer-p"), file("q", "layer-q")],
            nodes: &[node("lp", "p", "p", 1), node("lq", "q", "q", 1)],
            ..Default::default()
        }).unwrap();
        let pairs = [
            NodePair { layer_node_id: "lp".into(), base_node_id: "bp".into() },
            NodePair { layer_node_id: "lq".into(), base_node_id: "bq".into() },
        ];
        for (path, pair) in [("p", &pairs[0]), ("q", &pairs[1])] {
            assert_eq!(layer.replace_node_pairs(path, std::slice::from_ref(pair)).unwrap(), 1);
        }
        layer.return_paths_to_base(&["p"]).unwrap();
        assert!(layer.pairs_of_base_nodes(&["bp"]).unwrap().is_empty());
        assert!(layer.pairs_of_layer_nodes(&["lp"]).unwrap().is_empty());
        assert_eq!(layer.pairs_of_base_nodes(&["bq"]).unwrap(), [pairs[1].clone()]);
    }

    #[test]
    fn zit_return_paths_to_base_removes_override_causes() {
        let (dir, base) = writer("return-override-causes");
        base.write_batch(&StoreBatch {
            files: &[file("p", "base-p"), file("q", "base-q")],
            nodes: &[node("bp", "p", "p", 1), node("bq", "q", "q", 1)],
            ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.write_batch(&StoreBatch {
            files: &[file("p", "layer-p")], nodes: &[node("lp", "p", "p", 1)],
            ..Default::default()
        }).unwrap();
        let edges = [
            EdgeKey::from(&edge("bp", "bq", EdgeKind::Calls, Some(1))),
            EdgeKey::from(&edge("bq", "bp", EdgeKind::Calls, Some(2))),
        ];
        let returned = ReferenceKey::from(&reference("bp", "name", "p"));
        let old = OverrideCause::Name("old".into());
        let new = OverrideCause::Name("new".into());
        let edge_entries = |cause: OverrideCause| edges.iter().map(|hidden| EdgeOverride {
            hidden: hidden.clone(), causes: BTreeSet::from([cause.clone()]),
        }).collect::<Vec<_>>();
        let ref_entry = |cause| ReferenceOverride { hidden: returned.clone(), causes: BTreeSet::from([cause]) };
        layer.replace_edge_overrides(&edge_entries(old.clone())).unwrap();
        layer.replace_reference_overrides(&[ref_entry(old.clone())]).unwrap();
        layer.return_paths_to_base(&["p"]).unwrap();
        assert!(layer.edge_overrides().unwrap().is_empty());
        assert!(layer.reference_overrides().unwrap().is_empty());
        let parked_edge = EdgeKey::from(&edge("bq", "bq", EdgeKind::Calls, Some(9)));
        let parked_reference = ReferenceKey::from(&reference("bq", "other", "q"));
        layer.replace_edge_overrides(&[EdgeOverride {
            hidden: parked_edge.clone(), causes: BTreeSet::from([new.clone()]),
        }]).unwrap();
        layer.replace_reference_overrides(&[ReferenceOverride {
            hidden: parked_reference.clone(), causes: BTreeSet::from([new.clone()]),
        }]).unwrap();
        layer.retarget_edge_overrides(&[(parked_edge, edges[0].clone())]).unwrap();
        layer.retarget_reference_overrides(&[(parked_reference, returned.clone())]).unwrap();
        assert_eq!(layer.edge_overrides().unwrap(), [EdgeOverride {
            hidden: edges[0].clone(), causes: BTreeSet::from([new.clone()]),
        }]);
        assert_eq!(layer.reference_overrides().unwrap(), [ref_entry(new)]);
        assert_eq!(layer.drop_override_causes(&[old]).unwrap(), 0);
        assert_eq!(layer.edge_overrides().unwrap().len(), 1);
    }

    #[test]
    fn zit_return_paths_to_base_removes_the_whole_override_and_the_own_edge_at_its_key() {
        for (label, synthesis, reach) in [
            ("return-synthesis-claim", true, false),
            ("return-reach-claim", false, true),
            ("return-both-claims", true, true),
        ] {
            let (dir, base) = writer(label);
            let synthesized = |source, target, line| shared::Edge {
                metadata: serde_json::json!({"synthesizedBy": "test"}).as_object().cloned(),
                ..edge(source, target, EdgeKind::Calls, Some(line))
            };
            let edges = [synthesized("bp", "bq", 1), synthesized("bq", "bp", 2)];
            base.write_batch(&StoreBatch {
                files: &[file("p", "base-p"), file("q", "base-q")],
                nodes: &[node("bp", "p", "p", 1), node("bq", "q", "q", 1)],
                edges: &edges,
                ..Default::default()
            }).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            let cause = OverrideCause::Name("name".into());
            let entries = edges.iter().map(|edge| EdgeOverride {
                hidden: EdgeKey::from(edge), causes: BTreeSet::from([cause.clone()]),
            }).collect::<Vec<_>>();
            if reach {
                layer.replace_edge_overrides(&entries).unwrap();
            }
            if synthesis {
                SynthesisWrites::replace_synthesized_edges(&layer, &[], &[]).unwrap();
            }
            let own = edge("bq", "bp", EdgeKind::Calls, Some(2));
            layer.write_batch(&StoreBatch { edges: std::slice::from_ref(&own), ..Default::default() }).unwrap();
            assert_eq!(layer.edge_overrides().unwrap().len(), 2, "{label}");
            assert_eq!(layer.edges_into(&["bp"], &[]).unwrap(), std::slice::from_ref(&own), "{label}");

            layer.return_paths_to_base(&["p"]).unwrap();

            assert!(layer.edge_overrides().unwrap().is_empty(), "{label}");
            assert_eq!(layer.edges_into(&["bp"], &[]).unwrap(), std::slice::from_ref(&edges[1]), "{label}");
            assert_eq!(layer.edges_out("bp", &[]).unwrap(), std::slice::from_ref(&edges[0]), "{label}");
            assert_eq!(layer.drop_override_causes(&[cause]).unwrap(), 0, "{label}");
        }
    }

    #[test]
    fn zit_return_paths_to_base_restores_tombstoned_path() {
        let (dir, base) = writer("return-tombstone");
        base.write_batch(&StoreBatch { files: &[file("p", "base-p")], nodes: &[node("bp", "base", "p", 1)], ..Default::default() }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        handle.delete_file_rows("p").unwrap();
        assert!(handle.file_by_path("p").unwrap().is_none());
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["p".into()]));
        handle.return_paths_to_base(&["p"]).unwrap();
        assert_eq!(handle.file_by_path("p").unwrap().unwrap().content_hash, "base-p");
        assert_eq!(handle.nodes_by_file("p").unwrap().iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["bp"]);
        assert!(handle.held_paths().unwrap().is_empty());
    }

    #[test]
    fn zit_return_paths_to_base_removes_layer_only_path() {
        let (dir, base) = writer("return-layer-only");
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        handle.write_batch(&StoreBatch { files: &[file("p", "layer-p")], nodes: &[node("lp", "layer", "p", 1)], ..Default::default() }).unwrap();
        handle.return_paths_to_base(&["p"]).unwrap();
        assert!(handle.file_by_path("p").unwrap().is_none());
        assert!(handle.nodes_by_file("p").unwrap().is_empty());
        assert!(handle.held_paths().unwrap().is_empty());
    }

    #[test]
    fn zit_return_paths_to_base_leaves_plain_store_unchanged() {
        let (_dir, store) = writer("return-plain");
        store.write_batch(&StoreBatch { files: &[file("p", "hash-p"), file("q", "hash-q")], ..Default::default() }).unwrap();
        store.return_paths_to_base(&["p"]).unwrap();
        for (path, hash) in [("p", "hash-p"), ("q", "hash-q")] {
            assert_eq!(store.file_by_path(path).unwrap().unwrap().content_hash, hash);
        }
    }
}
