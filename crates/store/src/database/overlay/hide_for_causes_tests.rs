// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use shared::EdgeKind;

    use super::super::hide_for_causes::hide_for_causes;
    use super::super::override_rows::OverrideRows;
    use crate::database::test_store::{edge, seeded};
    use crate::layer_file::{EdgeOverride, LayerFileReads, OverrideCause};
    use crate::{EdgeKey, LayeredStore, StoreError};

    fn name(text: &str) -> OverrideCause {
        OverrideCause::Name(text.into())
    }

    #[test]
    fn zit_hides_for_every_cause_and_refuses_none() {
        let one = || BTreeSet::from([name("one")]);
        let two_kinds = || BTreeSet::from([name("one"), OverrideCause::ModuleConfigurationFile("Cargo.toml".into())]);
        let cases: [(&str, Vec<(BTreeSet<OverrideCause>, Option<bool>)>, BTreeSet<OverrideCause>); 3] = [
            ("an empty set is refused", vec![(BTreeSet::new(), None)], BTreeSet::new()),
            ("two causes are both recorded", vec![(two_kinds(), Some(true))], two_kinds()),
            (
                "a cause added to a hidden key unions",
                vec![(one(), Some(true)), (BTreeSet::from([name("two")]), Some(false))],
                BTreeSet::from([name("one"), name("two")]),
            ),
        ];
        for (case, steps, recorded) in cases {
            let (dir, base) = seeded("hide-for-causes");
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            let key = EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, None));
            for (causes, expected) in steps {
                let result = layer
                    .overlay
                    .write_transaction(|rows| hide_for_causes(rows, || OverrideRows::edge(&key), &causes, || "K".into()));
                match (result, expected) {
                    (Ok(hid), Some(want)) => assert_eq!(hid, want, "{case}"),
                    (Err(error @ StoreError::HideWithoutCause { .. }), None) => {
                        assert_eq!(error.to_string(), "a hide of K below the layer names no cause", "{case}");
                    }
                    (other, _) => panic!("{case}: {other:?}"),
                }
            }
            let expected: Vec<EdgeOverride> = if recorded.is_empty() {
                Vec::new()
            } else {
                vec![EdgeOverride { hidden: key, causes: recorded }]
            };
            assert_eq!(layer.edge_overrides().unwrap(), expected, "{case}");
        }
    }
}
