use super::deadline_index_facts::deadline_index_facts;
use index::{IndexBuildFacts, IndexState::{Complete, Partial}};

#[test]
fn deadline_index_facts_only_downgrades_complete_stacks() {
    for (state, stacked, expected) in [
        (Some(Complete), false, Some(Complete)),
        (Some(Complete), true, None),
        (Some(Partial), true, Some(Partial)),
        (None, true, None),
    ] {
        let facts = IndexBuildFacts {
            state, built_with_version: None, built_with_extraction_version: Some(12), stale: false,
        };
        let result = deadline_index_facts(Some(facts), stacked);
        assert_eq!(result.unwrap().state, expected);
    }
}
