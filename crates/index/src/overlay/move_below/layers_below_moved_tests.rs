// codechi:test zut
use super::layers_below_moved::layers_below_moved;
use ::store::layer_file::LayerBelow;

#[test]
fn compares_the_whole_recorded_chain_in_order() {
    let parent = LayerBelow {
        depth: 1,
        identity: "parent".into(),
        commit: "a".into(),
        scope_digest: "s".into(),
    };
    let root = LayerBelow {
        depth: 2,
        identity: "root".into(),
        ..parent.clone()
    };
    type Row = (&'static str, fn(&mut Vec<LayerBelow>), bool);
    let cases: &[Row] = &[
        ("spec rule 11 :150 none matches none", |_| {}, false),
        ("shorter", |v| v.truncate(1), true),
        ("reordered", |v| v.swap(0, 1), true),
        ("depth", |v| v[1].depth = 3, true),
        ("first identity", |v| v[0].identity = "p".into(), true),
        ("rebuilt", |v| v[1].identity = "new".into(), true),
        ("commit", |v| v[1].commit = "b".into(), true),
        ("scope", |v| v[1].scope_digest = "t".into(), true),
    ];
    let recorded = [parent, root];
    for &(case, change, expected) in cases {
        let mut now = recorded.to_vec();
        change(&mut now);
        assert_eq!(layers_below_moved(&recorded, &now), expected, "{case}");
    }
}
