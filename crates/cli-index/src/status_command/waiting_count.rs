use super::status_facts::StatusFacts;
use super::status_part::StatusPart;

pub(super) fn waiting_count(facts: &StatusFacts) -> usize {
    if facts.waiting_references > 0 {
        return facts.waiting_references;
    }
    if facts.not_read_in_time.contains(&StatusPart::Counts) {
        return 0;
    }
    facts.pending_refs
}
