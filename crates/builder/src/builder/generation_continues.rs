use std::path::Path;

use super::open_pinned_chain::open_pinned_chain;
use super::own_generation_target::OwnGenerationTarget;
use super::same_steps::same_steps;
use ::index::overlay::{overlay_currency_of, OverlayCurrency, REQUIRED_CHAIN_KEY};
use ::repo_state::RequiredChain;
use ::store::registry::GenerationRecord;
use ::store::LayeredStore;

pub(super) fn generation_continues(
    state_dir: &Path,
    generation: &GenerationRecord,
    target: &OwnGenerationTarget,
) -> bool {
    generation.pins == target.nearest
        && stopped_chain(state_dir, &generation.file, target).is_some_and(|chain| same_steps(&chain, &target.chain))
}

fn stopped_chain(state_dir: &Path, file: &Path, target: &OwnGenerationTarget) -> Option<RequiredChain> {
    let below = open_pinned_chain(state_dir, &target.pins).ok()?;
    let layer = LayeredStore::open(file, below).ok()?;
    if overlay_currency_of(&layer).ok()? != OverlayCurrency::Marked {
        return None;
    }
    RequiredChain::from_record(&layer.own_metadata(REQUIRED_CHAIN_KEY).ok()??)
}
