// codechi:test zit
use super::*;

#[test]
fn complete_only_with_no_reasons_but_data_files() {
    let one = CompletenessReason { kind: ReasonKind::Stale, detail: "1 file differs on disk from the index: a.rs".to_string() };
    let data = CompletenessReason { kind: ReasonKind::DataFiles, detail: "4".to_string() };
    let rows = [(vec![], true), (vec![one.clone()], false), (vec![data.clone()], true), (vec![data, one], false)];
    for (reasons, expected) in rows {
        assert_eq!(Completeness { reasons: reasons.clone() }.is_complete(), expected, "{reasons:?}");
    }
}
