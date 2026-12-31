// codechi:test zit
use super::*;

#[test]
fn complete_only_with_no_reasons_but_data_files() {
    let one = CompletenessReason { kind: ReasonKind::Stale, detail: "1 file differs on disk from the index: a.rs".to_string() };
    let rows = [(vec![], 0, true), (vec![one.clone()], 0, false), (vec![], 4, true), (vec![one], 4, false)];
    for (reasons, data_files, expected) in rows {
        let judged = Completeness { reasons, data_files };
        assert_eq!(judged.is_complete(), expected, "{judged:?}");
    }
}
