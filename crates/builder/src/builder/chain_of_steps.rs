use ::repo_state::{RequiredChain, RequiredStep, Revision};

pub(super) fn chain_of_steps(head: &str, branch: &str, steps: &[(&str, &str)]) -> RequiredChain {
    RequiredChain::Layers {
        head: Revision(head.into()),
        branch: Some(branch.into()),
        steps: steps
            .iter()
            .map(|(branch, commit)| RequiredStep { branch: Some((*branch).into()), commit: Revision((*commit).into()) })
            .collect(),
    }
}
