use super::{incomplete_index_reason, CompletenessReason, ReasonKind};

#[test]
fn incomplete_index_reason_counts_waiting_references_once() {
    let detail = "the index's last build or sync did not finish, and a sync is finishing it";
    for (unfinished, pending, expected) in [
        (0, 0, None),
        (2, 0, Some(detail.to_string())),
        (0, 1, Some(format!("{detail}: 1 reference waits for resolution"))),
        (2, 166980, Some(format!("{detail}: 166,980 references wait for resolution"))),
    ] {
        assert_eq!(
            incomplete_index_reason(unfinished, pending),
            expected.map(|detail| CompletenessReason { kind: ReasonKind::IncompleteIndex, detail }),
            "{unfinished}, {pending}"
        );
    }
}
