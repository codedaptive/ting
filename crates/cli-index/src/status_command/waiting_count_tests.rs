use super::status_facts::StatusFacts;
use super::status_part::StatusPart;
use super::waiting_count::waiting_count;

#[test]
fn waiting_count_prefers_known_waiting_references_then_read_counts() {
    for (waiting_references, pending_refs, not_read_in_time, expected) in [
        (3, 7, vec![], 3),
        (0, 7, vec![], 7),
        (0, 7, vec![StatusPart::Counts], 0),
    ] {
        let facts = StatusFacts { waiting_references, pending_refs, not_read_in_time, ..Default::default() };
        assert_eq!(waiting_count(&facts), expected, "{facts:?}");
    }
}
