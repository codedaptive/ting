// codechi:test zut
use crate::done::lineage::LineageRun;

#[test]
fn zut_fact() {
    let run = LineageRun {
        name: "r".into(),
        facts: [("levels", "3"), ("broke", "first"), ("broke", "second"), ("parent_level_2", "")]
            .into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect(),
        steps: vec![],
        guidance: vec![],
        ninth: vec![],
        parent_moves: vec![],
    };
    let mut failed = Vec::new();
    for (row, key, want) in [
        ("present", "levels", "3"),
        ("first of two", "broke", "first"),
        ("empty value", "parent_level_2", ""),
        ("absent", "watch", ""),
    ] {
        if run.fact(key) != want {
            failed.push(format!("{row}: {:?}", run.fact(key)));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
