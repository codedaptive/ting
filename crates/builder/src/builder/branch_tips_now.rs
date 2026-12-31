use std::path::Path;

use ::repo_state::Vcs;
use ::store::registry::BranchTip;

pub(super) fn branch_tips_now(vcs: &dyn Vcs, dir: &Path, branches: &[String]) -> Vec<BranchTip> {
    branches
        .iter()
        .filter_map(|branch| {
            let commit = vcs.ref_value(dir, &format!("refs/heads/{branch}")).ok()??;
            Some(BranchTip { branch: branch.clone(), commit: commit.0 })
        })
        .collect()
}
