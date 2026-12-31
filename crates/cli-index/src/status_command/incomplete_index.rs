use ::tool_support::completeness::{Completeness, CompletenessReason, ReasonKind, incomplete_index_detail};
use std::path::Path;

pub(super) fn incomplete_index(root: &Path) -> Completeness {
    let mut completeness = Completeness::default();
    completeness.add(Some(CompletenessReason {
        kind: ReasonKind::IncompleteIndex,
        detail: incomplete_index_detail(0, &[&root.to_string_lossy()]),
    }));
    completeness
}
