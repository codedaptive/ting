use ::repo_state::RequiredChain;

pub(super) fn same_shape(recorded: &RequiredChain, chain: &RequiredChain) -> bool {
    match (recorded, chain) {
        (
            RequiredChain::Layers { branch: then, steps: before, .. },
            RequiredChain::Layers { branch: now, steps: after, .. },
        ) => then == now && before.iter().map(|step| &step.branch).eq(after.iter().map(|step| &step.branch)),
        _ => false,
    }
}
