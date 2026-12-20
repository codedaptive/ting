// codechi:test zut
use std::cell::Cell;

use super::layer_reusable::layer_reusable;
use super::layer_reuse_facts::LayerReuseFacts;

#[test]
fn only_a_current_complete_layer_is_reusable() {
    let current = || LayerReuseFacts {
        current: true,
        pin_current: true,
        base_settled: true,
        base_epoch: Some("a".into()),
        pinned_epoch: Some("a".into()),
        stack_complete: true,
        dirty_paths_recorded: true,
        scope_digest: Some("a".into()),
    };
    let cases: &[(&str, fn(&mut LayerReuseFacts), bool, usize)] = &[
        ("current", |_| {}, true, 1),
        ("not current", |f| f.current = false, false, 0),
        ("stale pin", |f| f.pin_current = false, false, 0),
        ("unsettled base", |f| f.base_settled = false, false, 0),
        ("replaced base", |f| f.base_epoch = Some("b".into()), false, 0),
        ("legacy epochs", |f| (f.base_epoch, f.pinned_epoch) = (None, None), true, 1),
        ("one side missing", |f| f.pinned_epoch = None, false, 0),
        ("incomplete stack", |f| f.stack_complete = false, false, 0),
        ("missing paths", |f| f.dirty_paths_recorded = false, false, 0),
        ("missing digest", |f| f.scope_digest = None, false, 0),
        ("empty digest", |f| f.scope_digest = Some(String::new()), false, 0),
        ("changed scope", |f| f.scope_digest = Some("b".into()), false, 1),
    ];
    for &(label, change, expected, calls) in cases {
        let mut facts = current();
        change(&mut facts);
        let count = Cell::new(0);
        let digest = || {
            count.set(count.get() + 1);
            "a".into()
        };
        assert_eq!(layer_reusable(&facts, &digest), expected, "{label}");
        assert_eq!(count.get(), calls, "{label}");
    }
}
