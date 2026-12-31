use super::status_facts::StatusFacts;
use super::status_part::StatusPart::{Index, Lineage, Worktree};

#[test]
fn unread_message() {
    for (not_read_in_time, expected) in [
        (vec![], None),
        (vec![Index], Some("Not read in time: index format and state")),
        (vec![Worktree, Lineage, Index], Some("Not read in time: worktree check, lineage, index format and state")),
    ] {
        let facts = StatusFacts { not_read_in_time, ..Default::default() };
        assert_eq!(facts.unread_message().as_deref(), expected, "{:?}", facts.not_read_in_time);
    }
}
