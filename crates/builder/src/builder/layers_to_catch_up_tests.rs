// codechi:test zut
use std::cell::RefCell;
use std::path::Path;

use super::hold_key::HoldKey;
use super::layers_to_catch_up::layers_to_catch_up;
use crate::registry::{ProjectKind, ProjectLayer};

#[test]
fn layers_to_catch_up_after_base_reindexed() {
    let key = |root: &str, folder| HoldKey::of(Path::new(root), folder);
    let layer = |root: &str, kind, base: &str| ProjectLayer {
        root: root.to_owned(),
        kind,
        base: base.to_owned(),
    };
    let base = key("/nowhere/LatticeLib", None);
    let locus = key("/nowhere/LocusKit", None);
    let tooling = key("/nowhere/tooling", None);
    let locus_layer = layer("/nowhere/LocusKit", ProjectKind::Overlay, "/nowhere/LatticeLib");
    let tooling_layer = layer("/nowhere/tooling", ProjectKind::Overlay, "/nowhere/LatticeLib");
    let named_base = key("/nowhere/LatticeLib", Some("wo"));
    let named_locus = key("/nowhere/LocusKit", Some("wo"));

    for (name, base, layers, held, failed, stale, expected, consulted) in [
        (
            "empty list",
            base.clone(),
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ),
        (
            "two held stale overlays in order",
            base.clone(),
            vec![locus_layer.clone(), tooling_layer.clone()],
            vec![locus.clone(), tooling.clone()],
            vec![],
            vec![locus.clone(), tooling.clone()],
            vec![locus.clone(), tooling.clone()],
            vec![locus.clone(), tooling.clone()],
        ),
        (
            "failed over this base revision skips even the staleness read",
            base.clone(),
            vec![locus_layer.clone()],
            vec![locus.clone()],
            vec![locus.clone()],
            vec![locus.clone()],
            vec![],
            vec![],
        ),
        (
            "one failed overlay does not suppress its stale neighbor",
            base.clone(),
            vec![locus_layer.clone(), tooling_layer.clone()],
            vec![locus.clone(), tooling.clone()],
            vec![locus.clone()],
            vec![locus.clone(), tooling.clone()],
            vec![tooling.clone()],
            vec![tooling.clone()],
        ),
        (
            "current overlay skipped",
            base.clone(),
            vec![locus_layer.clone(), tooling_layer.clone()],
            vec![locus.clone(), tooling.clone()],
            vec![],
            vec![tooling.clone()],
            vec![tooling.clone()],
            vec![locus.clone(), tooling.clone()],
        ),
        (
            "unheld overlay not consulted for staleness",
            base.clone(),
            vec![locus_layer.clone(), tooling_layer.clone()],
            vec![tooling.clone()],
            vec![],
            vec![locus.clone(), tooling.clone()],
            vec![tooling.clone()],
            vec![tooling.clone()],
        ),
        (
            "index kind skipped",
            base.clone(),
            vec![layer("/nowhere/LocusKit", ProjectKind::Index, "/nowhere/LatticeLib")],
            vec![locus.clone()],
            vec![],
            vec![locus.clone()],
            vec![],
            vec![],
        ),
        (
            "overlay over another base skipped",
            base,
            vec![layer("/nowhere/LocusKit", ProjectKind::Overlay, "/nowhere/Other")],
            vec![locus.clone()],
            vec![],
            vec![locus],
            vec![],
            vec![],
        ),
        (
            "named folder preserved",
            named_base,
            vec![locus_layer],
            vec![named_locus.clone()],
            vec![],
            vec![named_locus.clone()],
            vec![named_locus.clone()],
            vec![named_locus],
        ),
    ] {
        let stale_calls = RefCell::new(Vec::new());
        let mut actual = Vec::new();
        layers_to_catch_up(
            &base,
            &layers,
            |candidate| held.contains(candidate),
            |candidate| failed.contains(candidate),
            |candidate| {
                stale_calls.borrow_mut().push(candidate.clone());
                stale.contains(candidate)
            },
            |candidate| actual.push(candidate.clone()),
        );
        assert_eq!(actual, expected, "{name}");
        assert_eq!(stale_calls.into_inner(), consulted, "{name}: stale calls");
    }
}
