// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use shared::EdgeKind;

    use crate::database::test_store::{edge, file, node, writer};
    use crate::layer_file::{EdgeOverride, LayerFileReads, LayerFileWrites, OverrideCause};
    use crate::{EdgeKey, EdgeReads, EdgeWrites, FileWrites, HideCauses, LayeredStore, StoreBatch, SynthesisWrites};

    #[test]
    fn zit_replacing_synthesis_keeps_an_edge_below_on_its_target_s_pair() {
        let (dir, base) = writer("synthesis-absent-target");
        let value = edge("source", "old", EdgeKind::Calls, Some(1));
        base.write_batch(&StoreBatch {
            nodes: &[node("source", "source", "b.ts", 1), node("old", "target", "a.ts", 1)],
            files: &[file("a.ts", "old"), file("b.ts", "b")],
            edges: &[value.clone()], ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        FileWrites::replace_file_rows(&layer, &["a.ts"], &StoreBatch {
            nodes: &[node("new", "target", "a.ts", 2)], files: &[file("a.ts", "new")], ..Default::default()
        }).unwrap();
        SynthesisWrites::replace_synthesized_edges(&layer, &[], &[]).unwrap();
        assert_eq!(layer.edges_of_kind(&[]).unwrap(), [edge("source", "new", EdgeKind::Calls, Some(1))]);
    }

    #[test]
    fn zit_a_synthesis_claim_outlives_the_causes_of_the_same_key() {
        for (label, synthesis_first, removed_edges) in [
            ("synthesis-then-causes", true, 1),
            ("causes-then-synthesis", false, 0),
        ] {
            let (dir, base) = writer(label);
            let mut value = edge("source", "target", EdgeKind::Calls, Some(1));
            value.metadata = serde_json::json!({"synthesizedBy": "test"}).as_object().cloned();
            base.write_batch(&StoreBatch {
                nodes: &[node("source", "source", "a.ts", 1), node("target", "target", "b.ts", 1)],
                files: &[file("a.ts", "a"), file("b.ts", "b")],
                edges: &[value.clone()], ..Default::default()
            }).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            let key = EdgeKey::from(&value);
            let cause = OverrideCause::Name("target".into());
            let causes = BTreeSet::from([cause.clone()]);
            let hide = || EdgeWrites::delete_edges_by_key(
                &layer, std::slice::from_ref(&key), &HideCauses::from([(key.clone(), causes.clone())]),
            ).unwrap();
            if synthesis_first {
                let report = SynthesisWrites::replace_synthesized_edges(&layer, &[], &[]).unwrap();
                assert_eq!(report.removed_edges, removed_edges, "{label}");
                hide();
            } else {
                hide();
                let report = SynthesisWrites::replace_synthesized_edges(&layer, &[], &[]).unwrap();
                assert_eq!(report.removed_edges, removed_edges, "{label}");
            }
            assert_eq!(layer.edge_overrides().unwrap(), [EdgeOverride { hidden: key.clone(), causes }], "{label}");
            assert_eq!(layer.drop_override_causes(&[cause]).unwrap(), 0, "{label}");
            assert_eq!(layer.edge_overrides().unwrap(), [EdgeOverride {
                hidden: key, causes: BTreeSet::new(),
            }], "{label}");
            assert!(layer.edges_of_kind(&[]).unwrap().is_empty(), "{label}");
        }
    }
}
