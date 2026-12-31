// codechi:test zut
use super::overrides_from_moved::overrides_from_moved;
use shared::{EdgeKind, ReferenceKind};
use std::collections::BTreeSet;
use store::layer_file::{EdgeOverride, OverrideCause, ReferenceOverride};
use store::{EdgeKey, ReferenceKey};

#[test]
fn drops_only_overrides_starting_in_moved_or_missing_sources() {
    let causes = BTreeSet::from([OverrideCause::Name("run".into())]);
    let edge = |id: &str| EdgeOverride {
        hidden: EdgeKey {
            source: id.into(),
            target: "changed".into(),
            kind: EdgeKind::Calls,
            line: Some(2),
            col: Some(4),
        },
        causes: causes.clone(),
    };
    let parked = |id: &str| ReferenceOverride {
        hidden: ReferenceKey {
            from_node_id: id.into(),
            reference_name: "run".into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 2,
            col: 4,
        },
        causes: causes.clone(),
    };
    for (name, id, expected) in [
        ("moved", "changed", (vec![edge("changed")], vec![parked("changed")])),
        ("gone", "lost", (vec![edge("lost")], vec![parked("lost")])),
        ("only target moved", "fixed", (vec![], vec![])),
    ] {
        let actual = overrides_from_moved(
            &[edge(id)],
            &[parked(id)],
            &|node| (node != "lost").then(|| format!("{node}.rs")),
            &BTreeSet::from(["changed.rs".into()]),
        );
        assert_eq!(actual, expected, "{name}");
    }
}
