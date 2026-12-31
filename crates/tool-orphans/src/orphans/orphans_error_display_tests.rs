// codechi:test zut
use crate::orphans::OrphansError;

#[test]
fn display_preserves_the_search_failure_message() {
    assert_eq!(OrphansError::Search("search unavailable".into()).to_string(), "search unavailable");
}

#[test]
fn display_preserves_the_incomplete_search_message() {
    assert_eq!(OrphansError::MentionSearchIncomplete("mention incomplete".into()).to_string(), "mention incomplete");
}
