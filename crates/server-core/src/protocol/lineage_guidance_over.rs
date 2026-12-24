use std::path::Path;

pub fn lineage_guidance_over(root: &Path) -> Option<String> {
    guidance_with(root, |path| ::repo_state::lineage_over_ceiling(&::shared::git::default_vcs(), path))
}

pub(super) fn guidance_with(root: &Path, over: impl FnOnce(&Path) -> Option<usize>) -> Option<String> {
    over(root).map(|levels| super::lineage_guidance(root, levels))
}
