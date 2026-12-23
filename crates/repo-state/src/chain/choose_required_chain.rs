use std::path::Path;

use super::{read_folder_lineage, FolderLineage, RequiredChain, RequiredStep};
use crate::{Layer, Revision, Vcs, VcsError};

pub fn choose_required_chain(
    vcs: &dyn Vcs,
    dir: &Path,
    recorded: Option<&RequiredChain>,
) -> Result<RequiredChain, VcsError> {
    let layers = match read_folder_lineage(vcs, dir)? {
        FolderLineage::Flat => return Ok(RequiredChain::Flat),
        FolderLineage::Unborn => return Ok(RequiredChain::OwnLayer),
        FolderLineage::Layers(layers) => layers,
    };
    let [lower @ .., parent, own] = layers.as_slice() else {
        return Ok(RequiredChain::OwnLayer);
    };
    let steps = match recorded {
        Some(RequiredChain::Layers { head, branch, steps })
            if *branch == own.branch
                && steps.iter().map(|s| &s.branch).eq(lower.iter().chain([parent]).map(|l| &l.branch))
                && keep_steps(vcs, dir, head, own, steps)? => steps.clone(),
        _ => first_steps(vcs, dir, own, parent, lower)?,
    };
    Ok(RequiredChain::Layers {
        head: own.commit.clone(),
        branch: own.branch.clone(),
        steps,
    })
}

fn keep_steps(
    vcs: &dyn Vcs,
    dir: &Path,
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
    if !vcs.is_ancestor(dir, &required.commit, &own.commit)? {
        return Ok(false);
    }
    let Some(base) = &own.base else {
        return Ok(true);
    };
    Ok(base == &required.commit
        || !vcs.is_ancestor(dir, &required.commit, base)?
        || vcs.is_ancestor(dir, base, old)?)
}

fn first_steps(
    vcs: &dyn Vcs,
    dir: &Path,
    own: &Layer,
    parent: &Layer,
    lower: &[Layer],
) -> Result<Vec<RequiredStep>, VcsError> {
    let missing = || VcsError::Failed("histories share no base".into());
    let mut commit = own.base.clone().ok_or_else(missing)?;
    let mut steps = Vec::with_capacity(lower.len() + 1);
    let mut branch = &parent.branch;
    for layer in lower.iter().rev() {
        let base = vcs.merge_base(dir, &commit, &layer.commit)?.ok_or_else(missing)?;
        steps.push(RequiredStep { branch: branch.clone(), commit });
        branch = &layer.branch;
        commit = base;
    }
    steps.push(RequiredStep { branch: branch.clone(), commit });
    steps.reverse();
    Ok(steps)
}
