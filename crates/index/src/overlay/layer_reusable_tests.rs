// codechi:test zut
use super::layer_reusable::layer_reusable;
use super::layer_reuse_facts::LayerReuseFacts;

#[test]
fn only_a_current_complete_layer_is_reusable() {
    let current = || LayerReuseFacts {
        build_mark: false,
        own_complete: true,
        pin_current: true,
        base_settled: true,
        stack_complete: true,
        own_commit_recorded: true,
        folding: false,
        dirty_paths_recorded: true,
        scope_digest: Some("a".into()),
        current_scope_digest: "a".into(),
    };
    let cases: &[(&str, fn(&mut LayerReuseFacts), bool)] = &[
        ("current", |_| {}, true),
        ("building", |f| f.build_mark = true, false),
        ("incomplete layer", |f| f.own_complete = false, false),
        ("stale pin", |f| f.pin_current = false, false),
        ("unsettled base", |f| f.base_settled = false, false),
        ("incomplete stack", |f| f.stack_complete = false, false),
        ("missing commit", |f| f.own_commit_recorded = false, false),
        ("folding", |f| f.folding = true, false),
        ("missing paths", |f| f.dirty_paths_recorded = false, false),
        ("missing digest", |f| f.scope_digest = None, false),
        ("empty digest", |f| f.scope_digest = Some(String::new()), false),
        ("changed scope", |f| f.current_scope_digest = "b".into(), false),
    ];
    for &(label, change, expected) in cases {
        let mut facts = current();
        change(&mut facts);
        assert_eq!(layer_reusable(&facts), expected, "{label}");
    }
}
