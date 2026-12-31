use ::shared::{EdgeKind, Language, NodeKind};

use super::hidden_totals::HiddenTotals;

pub(super) fn sample() -> HiddenTotals {
    HiddenTotals {
        nodes: [(NodeKind::File, 1)].into(),
        edges: [(EdgeKind::Calls, 2)].into(),
        files: [(Language::Rust, 3)].into(),
        parsed_files: [(Language::Rust, 4)].into(),
        parsed: [(Language::Javascript, -1)].into(),
        pending: 5,
    }
}

#[test]
fn signed_add_and_subtract_drop_cancellations() {
    let mut totals = sample();
    let delta = HiddenTotals {
        nodes: [(NodeKind::File, -1), (NodeKind::Class, 2)].into(),
        parsed: [(Language::Javascript, 1)].into(),
        pending: -2,
        ..Default::default()
    };
    totals.add(&delta);
    assert_eq!(totals, HiddenTotals {
        nodes: [(NodeKind::Class, 2)].into(),
        parsed: Default::default(),
        pending: 3,
        ..sample()
    });
    totals.sub(&sample());
    assert_eq!(totals, delta);
    totals.sub(&delta);
    assert_eq!(totals, HiddenTotals::default());
}
