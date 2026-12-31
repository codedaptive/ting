use std::collections::BTreeSet;
use std::path::Path;

use ::repo_state::{Revision, Vcs, VcsError};

pub(super) fn base_changed_paths(
    vcs: &dyn Vcs,
    folder: &Path,
    recorded: Option<&str>,
    base: &Revision,
) -> Result<BTreeSet<String>, VcsError> {
    let Some(from) = recorded.filter(|rev| !rev.is_empty() && *rev != base.0) else {
        return Ok(BTreeSet::new());
    };
    Ok(vcs.changed_between(folder, &Revision(from.to_owned()), base)?
        .into_iter()
        .map(|change| change.path)
        .collect())
}
