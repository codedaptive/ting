use ::index::{IndexBuildFacts, IndexState};

pub(super) fn deadline_index_facts(
    facts: Option<IndexBuildFacts>,
    stacked: bool,
) -> Option<IndexBuildFacts> {
    match facts {
        Some(f) if stacked && f.state == Some(IndexState::Complete) => {
            Some(IndexBuildFacts { state: None, ..f })
        }
        _ => facts,
    }
}
