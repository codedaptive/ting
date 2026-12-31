use crate::{choose_required_chain_with_facts, FolderLineage, Layer, RequiredChain, RequiredStep, Revision};

fn chain(head: &str, main: &str, team: &str, zone: &str) -> RequiredChain {
    RequiredChain::Layers {
        head: Revision(head.into()),
        branch: Some("work".into()),
        steps: [("main", main), ("team", team), ("zone", zone)]
            .map(|(branch, commit)| RequiredStep {
                branch: Some(branch.into()),
                commit: Revision(commit.into()),
            })
            .into(),
    }
}

#[test]
fn choose_required_chain_with_facts_pins_lower_steps_on_head_changes() {
    let layer = |branch: &str, tip: &str, base: Option<&str>| Layer {
        branch: Some(branch.into()),
        commit: Revision(tip.into()),
        base: base.map(|r| Revision(r.into())),
        changes: vec![],
    };
    let lineage = FolderLineage::Layers(vec![
        layer("main", "m3", None),
        layer("team", "t3", Some("m3")),
        layer("zone", "z3", Some("t3")),
        layer("work", "h2", Some("z2")),
    ]);
    let recorded = chain("h1", "m1", "t1", "z1");
    let kept = chain("h2", "m1", "t1", "z1");
    let fresh = chain("h2", "m2", "t2", "z2");
    for (case, held, newer, already_held, expected) in [
        ("dropped required commit", false, None, None, &fresh),
        ("unrelated base", true, Some(false), None, &kept),
        ("sibling joined", true, Some(true), Some(true), &kept),
        ("took in newer commits", true, Some(true), Some(false), &fresh),
    ] {
        let chosen = choose_required_chain_with_facts(
            &lineage,
            Some(&recorded),
            |above, tip| {
                assert_eq!(expected, &fresh, "{case}: unnecessary merge base");
                let base = match (above.0.as_str(), tip.0.as_str()) {
                    ("z2", "t3") => "t2",
                    ("t2", "m3") => "m2",
                    pair => panic!("{case}: unexpected merge base {pair:?}"),
                };
                Ok(Some(Revision(base.into())))
            },
            |ancestor, descendant| match (ancestor.0.as_str(), descendant.0.as_str()) {
                ("z1", "h2") => Ok(held),
                ("z1", "z2") => Ok(newer.expect(case)),
                ("z2", "h1") => Ok(already_held.expect(case)),
                pair => panic!("{case}: unexpected ancestry {pair:?}"),
            },
        );
        assert_eq!(&chosen.expect(case), expected, "{case}");
    }
}
