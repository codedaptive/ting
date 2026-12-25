use ::repo_state::RequiredChain;

pub(super) fn same_steps(recorded: &RequiredChain, chain: &RequiredChain) -> bool {
    match (recorded, chain) {
        (
            RequiredChain::Layers { branch: then, steps: before, .. },
            RequiredChain::Layers { branch: now, steps: after, .. },
        ) => then == now && before == after,
        _ => false,
    }
}
