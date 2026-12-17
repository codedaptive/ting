// codechi:test zit
use super::*;

#[test]
fn an_unsettled_answer_is_cut_short_by_the_index_changing() {
    assert_eq!(
        unsettled_completeness().reasons,
        [CompletenessReason {
            kind: ReasonKind::CutShort,
            detail: "cut short by the index changing during all 3 reads".to_string(),
        }]
    );
}
