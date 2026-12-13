//! Completeness is measured against delivered spans and trusted coverage, not a renderer's mode flag.
use tool_explore_budget::FileSection;
use tool_explore_notes::{elided_wanted_spans, ExplorePartialFile};
pub(crate) fn explore_trimmed_files(sections: &[FileSection]) -> Vec<ExplorePartialFile> {
    sections
        .iter()
        .filter(|s| !s.body.is_empty())
        .filter_map(|s| {
            let mut delivered = s.delivered_ranges.clone();
            delivered.extend(&s.covered);
            let elided = elided_wanted_spans(&s.wanted, &delivered);
            if elided.is_empty() {
                None
            } else {
                Some(ExplorePartialFile { file_path: s.path.clone(), elided })
            }
        })
        .collect()
}
