use std::path::Path;

use super::open_own_view::open_own_view;
use ::index::overlay::REQUIRED_CHAIN_KEY;
use ::repo_state::{RequiredChain, Vcs};
use ::store::registry::RegistryState;

pub(super) fn recorded_required_chain(
    state_dir: &Path,
    registry: &RegistryState,
    vcs: &dyn Vcs,
    root: &Path,
    index_folder: Option<&str>,
) -> Option<RequiredChain> {
    let view = open_own_view(state_dir, registry, vcs, root, index_folder)?.ok()?;
    RequiredChain::from_record(&view.own_metadata(REQUIRED_CHAIN_KEY).ok()??)
}
