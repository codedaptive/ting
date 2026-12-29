use super::split_layers::split_layers;
use super::{FolderLineage, RequiredChain, RequiredStep};
use crate::{Layer, Revision, VcsError};

pub fn choose_required_chain_with_facts(
    lineage: &FolderLineage,
    recorded: Option<&RequiredChain>,
    merge_base: impl FnMut(&Revision, &Revision) -> Result<Option<Revision>, VcsError>,
    is_ancestor: impl FnMut(&Revision, &Revision) -> Result<bool, VcsError>,
) -> Result<RequiredChain, VcsError> {
    if matches!(lineage, FolderLineage::Flat) {
        return Ok(RequiredChain::Flat);
    }
    let Some((lower, parent, own)) = split_layers(lineage) else {
        return Ok(RequiredChain::OwnLayer);
    };
    let steps = match recorded {
        Some(RequiredChain::Layers { head, branch, steps })
            if *branch == own.branch
                && steps.iter().map(|s| &s.branch).eq(lower.iter().chain([parent]).map(|l| &l.branch))
                && keep_steps(is_ancestor, head, own, steps)? => steps.clone(),
        _ => first_steps(merge_base, own, parent, lower)?,
    };
    Ok(RequiredChain::Layers {
        head: own.commit.clone(),
        branch: own.branch.clone(),
        steps,
    })
}

fn keep_steps(
    mut is_ancestor: impl FnMut(&Revision, &Revision) -> Result<bool, VcsError>,
    old: &Revision,
    own: &Layer,
    steps: &[RequiredStep],
) -> Result<bool, VcsError> {
    if old == &own.commit {
        return Ok(true);
    }
    let Some(required) = steps.last() else {
        return Ok(false);
    };
    if !is_ancestor(&required.commit, &own.commit)? {
        return Ok(false);
    }
    let Some(base) = &own.base else {
        return Ok(true);
    };
    Ok(base == &required.commit || !is_ancestor(&required.commit, base)? || is_ancestor(base, old)?)
}

fn first_steps(
    mut merge_base: impl FnMut(&Revision, &Revision) -> Result<Option<Revision>, VcsError>,
    own: &Layer,
    parent: &Layer,
    lower: &[Layer],
) -> Result<Vec<RequiredStep>, VcsError> {
    let missing = || VcsError::Failed("histories share no base".into());
    let mut commit = own.base.clone().ok_or_else(missing)?;
    let mut steps = Vec::with_capacity(lower.len() + 1);
    let mut branch = &parent.branch;
    for layer in lower.iter().rev() {
        let base = merge_base(&commit, &layer.commit)?.ok_or_else(missing)?;
        steps.push(RequiredStep { branch: branch.clone(), commit });
        branch = &layer.branch;
        commit = base;
    }
    steps.push(RequiredStep { branch: branch.clone(), commit });
    steps.reverse();
    Ok(steps)
}
