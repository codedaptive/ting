use super::{cold_run_tests::reference, ColdTally};
use ::shared::EdgeKind;
#[test]
fn failed_rows_return_in_row_order() {
    let tally = ColdTally {
        failed_refs: vec![
            reference(9, "later", EdgeKind::Extends),
            reference(3, "first", EdgeKind::Calls),
        ],
        ..Default::default()
    };
    assert_eq!(
        tally
            .into_output()
            .failed_refs
            .iter()
            .map(|r| r.row_id)
            .collect::<Vec<_>>(),
        [Some(3), Some(9)]
    );
}
