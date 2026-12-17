// codechi:test zit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
use super::*;
#[test]
fn contract() {
    let mut d = diag();
    d.note_candidate(
        "a",
        ExploreCandidateMeta {
            rank: 3,
            ..Default::default()
        },
    );
    d.note_candidate(
        "a",
        ExploreCandidateMeta {
            rank: 2,
            ..Default::default()
        },
    );
    let r = d.build_report("", 0, 0, 0);
    assert_eq!(r["files"].as_array().unwrap().len(), 1);
    assert_eq!(r["files"][0]["rank"], 2);
}
