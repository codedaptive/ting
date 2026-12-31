// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use ::shared::{EdgeKind, Language};
    use crate::database::test_store::{edge, reference, seeded, writer};
    use crate::layer_file::{LayerFileReads, OverrideCause, ReferenceOverride};
    use crate::{EdgeKey, EdgeReads, HideCauses, IndexLayer, LayeredStore, ReferenceKey, ReferenceWrites, StoreBatch, StoreError};

    #[test]
    fn zit_parking_base_reference_adds_override_and_moves_content_revision() {
        let (dir, base) = writer("write-reference-override");
        let value = reference("a", "missing", "a.ts");
        base.write_batch(&StoreBatch { references: &[value.clone()], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let before = layer.content_revision().unwrap();
        let key = ReferenceKey::from(&value);
        let causes = BTreeSet::from([OverrideCause::Name("missing".into()), OverrideCause::ModuleConfigurationFile("Cargo.toml".into())]);
        assert_eq!(ReferenceWrites::park_references_by_key(&layer, std::slice::from_ref(&key), &HideCauses::from([(key.clone(), causes.clone())])).unwrap(), 1);
        assert!(layer.content_revision().unwrap() > before);
        assert_eq!(layer.reference_overrides().unwrap(), [ReferenceOverride { hidden: key, causes }]);
    }

    #[test]
    fn zit_second_key_write_or_requeue_adds_only_the_reach_of_the_matched_copy() {
        let first = OverrideCause::Name("initial".into());
        let extra = OverrideCause::ModuleConfigurationFile("package.json".into());
        let name = OverrideCause::Name("get".into());
        for (operation, added, changed, expected) in [
            ("park", true, 1, vec![first.clone(), extra.clone()]),
            ("park", false, 1, vec![first.clone()]),
            ("delete", true, 1, vec![first.clone(), extra.clone()]),
            ("delete", false, 1, vec![first.clone()]),
            ("delete again", true, 0, vec![first.clone(), extra.clone()]),
            ("names", true, 1, vec![first.clone(), name]),
            ("names", false, 1, vec![first.clone()]),
            ("empty names", false, 0, vec![first.clone()]),
            ("language", true, 1, vec![first.clone(), extra.clone()]),
            ("language", false, 1, vec![first.clone()]),
            ("files", true, 1, vec![first.clone(), extra.clone()]),
            ("files", false, 1, vec![first.clone()]),
        ] {
            let (dir, base) = seeded("second-reference-write");
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
            let key = ReferenceKey::from(&reference("a1", "store.get", "a.ts"));
            let keys = std::slice::from_ref(&key);
            let initial = HideCauses::from([(key.clone(), BTreeSet::from([first.clone()]))]);
            if operation == "delete again" {
                layer.delete_references_by_key(keys, &initial).unwrap();
            } else {
                layer.park_references_by_key(keys, &initial).unwrap();
            }
            let reach = if added { BTreeSet::from([extra.clone()]) } else { BTreeSet::new() };
            let causes = HideCauses::from([(key.clone(), reach.clone())]);
            let count = match operation {
                "park" => layer.park_references_by_key(keys, &causes).unwrap(),
                "delete" | "delete again" => layer.delete_references_by_key(keys, &causes).unwrap(),
                "names" => layer.requeue_parked_references(if added { Some(&["get", "other"]) } else { None }).unwrap(),
                "empty names" => layer.requeue_parked_references(Some(&[])).unwrap(),
                "language" => layer.requeue_parked_references_by_language(Language::Typescript, Some(&["store"]), &reach).unwrap().0,
                "files" => layer.requeue_parked_references_in_files(&["a.ts".into()], &reach, None).unwrap().value.0,
                _ => unreachable!(),
            };
            assert_eq!(count, changed, "{operation} added={added}");
            let entry = ReferenceOverride { hidden: key, causes: expected.into_iter().collect() };
            assert_eq!(layer.reference_overrides().unwrap(), [entry], "{operation} added={added}");
        }
    }

    #[test]
    fn zit_a_base_key_is_hidden_only_with_its_causes() {
        let key = ReferenceKey::from(&reference("a1", "store.get", "a.ts"));
        let call = edge("b1", "a2", EdgeKind::Calls, None);
        let chosen = BTreeSet::from([OverrideCause::Name("chosen".into())]);
        for (case, refused, hidden, copies) in [
            ("park without a cause", true, vec![], 0),
            ("replace without a cause", true, vec![], 0),
            ("files without reach", false, vec![], 0),
            ("park a repeated key", false, vec![ReferenceOverride { hidden: key.clone(), causes: chosen.clone() }], 1),
        ] {
            let (dir, base) = seeded("layered-hide-causes");
            if case == "files without reach" {
                base.park_references_by_key(std::slice::from_ref(&key), &HideCauses::new()).unwrap();
            }
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            let before = layer.content_revision().unwrap();
            let result = match case {
                "park without a cause" => {
                    ReferenceWrites::park_references_by_key(&layer, std::slice::from_ref(&key), &HideCauses::new()).map(drop)
                }
                "replace without a cause" => ReferenceWrites::replace_edges_by_key_with_references(
                    &layer, &[EdgeKey::from(&call)], &[reference("b1", "Beta", "b.ts")], &HideCauses::new(),
                ).map(drop),
                "files without reach" => {
                    layer.layered_requeue_parked_references_in_files(&["a.ts".to_string()], &BTreeSet::new(), None).map(drop)
                }
                "park a repeated key" => ReferenceWrites::park_references_by_key(
                    &layer, &[key.clone(), key.clone()], &HideCauses::from([(key.clone(), chosen.clone())]),
                ).map(drop),
                _ => unreachable!(),
            };
            assert_eq!(matches!(result, Err(StoreError::HideWithoutCause { .. })), refused, "{case}");
            assert_eq!(layer.reference_overrides().unwrap(), hidden, "{case}");
            assert!(layer.edge_overrides().unwrap().is_empty(), "{case}");
            assert_eq!(layer.overlay.rows().count("unresolved_refs", None).unwrap(), copies, "{case}");
            assert_eq!(layer.edges_out("b1", &[]).unwrap(), [call.clone()], "{case}");
            if refused {
                assert_eq!(layer.content_revision().unwrap(), before, "{case}");
            }
        }
    }
}
