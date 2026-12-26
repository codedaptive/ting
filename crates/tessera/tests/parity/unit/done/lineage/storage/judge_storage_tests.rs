// codechi:test zut
use crate::done::lineage::storage::judge_storage;
use crate::done::RuleOutcome::Fail;
use crate::done::RuleVerdict;
use crate::lineage_storage_fixtures::{run, step};

#[test]
fn zut_judge_storage() {
    let steps = [step("01-first-checkout", vec![], Some(31)), step("02-edit", vec![], None)];
    for (row, facts, records, expected) in [
        ("broke", vec![("broke", "")], &[][..], vec![]),
        ("not ready", vec![("not_ready", "level_2 900")], &[], vec![]),
        ("missing", vec![("layout", "plain")], &[], vec![RuleVerdict {
            rule: 80,
            answer: "r/storage".into(),
            line: None,
            outcome: Fail("no storage record".into()),
            owner: "parity crates/tessera/tests/parity/scenarios/lineage/storage.sh".into(),
        }]),
        ("recorded", vec![], &steps[..], vec![]),
        ("recorded before break", vec![("broke", "late")], &steps[..], vec![]),
    ] {
        assert_eq!(judge_storage(&run("r", &facts), records), expected, "{row}");
    }
}
