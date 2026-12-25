use super::drop_or_hide::drop_or_hide;
use ::shared::EdgeKind;
use ::store::layer_file::{EdgeOverride, OverrideCause};
use ::store::EdgeKey;

#[test]
fn only_edges_below_get_an_unpaired_target_override() {
    let key = |target: &str| EdgeKey {
        source: "caller".into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        line: Some(7),
        col: Some(2),
    };
    let below = EdgeOverride {
        hidden: key("lower"),
        causes: [OverrideCause::UnpairedNode("lower".into())].into(),
    };
    for (name, keys, expected) in [
        ("own", vec![key("local")], vec![]),
        ("below", vec![key("lower")], vec![below.clone()]),
        ("mixed", vec![key("local"), key("lower")], vec![below]),
    ] {
        let mut dropped = Vec::new();
        let overrides = drop_or_hide(&keys, |edge| {
            dropped.push(edge.clone());
            Ok(u64::from(edge.target == "local"))
        })
        .unwrap();
        assert_eq!(dropped, keys, "{name}");
        assert_eq!(overrides, expected, "{name}");
    }
}
