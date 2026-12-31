// codechi:test zut
use std::cell::Cell;

use super::{route_pending_counts, LayerScope, PendingChangeCounts, PlainScope, SettledScope};
use crate::Revision;

#[test]
fn route_pending_counts_uses_only_eligible_counters() {
    let plain = || {
        Some(SettledScope::Plain(PlainScope {
            recorded: Revision("abc".into()),
            previous: vec![],
        }))
    };
    let layer = Some(SettledScope::Layer(LayerScope {
        recorded: Revision("abc".into()),
        previous: vec![],
        held: Default::default(),
    }));
    let watched = [String::from("a.rs")];
    let paths = Some(watched.as_slice());
    let counts = |added| PendingChangeCounts {
        added,
        ..Default::default()
    };
    for (label, scope, watch, head, recorded, scoped, expected, calls) in [
        ("plain watched", plain(), paths, true, true, true, 1, (true, true)),
        ("head moved", plain(), paths, false, true, true, 3, (true, false)),
        ("recorded declined", plain(), paths, true, false, true, 3, (true, true)),
        ("layer", layer, None, true, true, true, 2, (false, false)),
        ("scope declined", plain(), None, true, true, false, 4, (false, false)),
        ("not watched", plain(), None, true, true, true, 3, (false, false)),
        ("unsettled watched at recorded head", None, paths, true, true, true, 4, (false, false)),
    ] {
        let checked_head = Cell::new(false);
        let tried_recorded = Cell::new(false);
        let actual = route_pending_counts(
            scope,
            watch,
            || {
                checked_head.set(true);
                Ok(head)
            },
            |_| {
                tried_recorded.set(true);
                Ok(recorded.then_some(counts(1)))
            },
            |_| Ok(scoped.then_some(counts(2))),
            |_| Ok(scoped.then_some(counts(3))),
            || Ok(counts(4)),
        )
        .unwrap();
        assert_eq!(actual, counts(expected), "{label}");
        assert_eq!((checked_head.get(), tried_recorded.get()), calls, "{label}");
    }
}
