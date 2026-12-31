use std::path::Path;

use super::{choose_required_chain_with_facts, read_folder_lineage, RequiredChain};
use crate::{Vcs, VcsError};

pub fn choose_required_chain(
    vcs: &dyn Vcs,
    dir: &Path,
    recorded: Option<&RequiredChain>,
) -> Result<RequiredChain, VcsError> {
    choose_required_chain_with_facts(
        &read_folder_lineage(vcs, dir)?,
        recorded,
        |above, tip| vcs.merge_base(dir, above, tip),
        |ancestor, descendant| vcs.is_ancestor(dir, ancestor, descendant),
    )
}
