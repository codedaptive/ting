//! Prove only byte-exact disk spans; a signature is excluded when trimming changes its source bytes.
use crate::{SourcePart, SourceView};
use tool_explore_session::ExploreLineRange;
pub fn prove_emitted_ranges(view: &SourceView<'_>, parts: &[SourcePart]) -> Vec<ExploreLineRange> {
    parts
        .iter()
        .filter_map(|part| {
            let raw = view.render(part.range)?;
            // A continuation note may follow the source, but no transformed prefix proves delivery of that line.
            part.text.starts_with(&raw.text).then_some(raw.range)
        })
        .collect()
}
