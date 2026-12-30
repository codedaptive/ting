// codechi:test zut
use crate::done::lineage::compare_level;

#[test]
fn zut_compare_level() {
    let mut failed = Vec::new();
    for (answer, want) in [
        ("r/level-2/head-fresh/query", Some(2)),
        ("r/level-12/head-fresh/query", Some(12)),
        ("r/edit/edited/query", None),
        ("r/level-0/a/q", None),
        ("r/level-x/a/q", None),
        ("r/depth/level-1", None),
        ("r", None),
    ] {
        let got = compare_level(answer);
        if got != want {
            failed.push(format!("{answer}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
