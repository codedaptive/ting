use std::path::Path;

use super::OverCeiling;
use ::repo_state::lineage_over_ceiling;
use ::shared::git::default_vcs;

pub(super) fn lineage_refusal(root: &Path) -> Option<OverCeiling> {
    lineage_over_ceiling(&default_vcs(), root).map(|levels| OverCeiling {
        root: root.display().to_string(),
        levels,
    })
}
