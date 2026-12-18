use std::collections::BTreeSet;

use super::{synthesize_layer, LayerSynthesisWriter, SYNTHESIS_PENDING_KEY};
use ::resolve_base::store_context::StoreContext;
use ::store::{Store, StoreError};

pub fn refresh_layer_synthesis(
    store: &Store,
    ctx: &StoreContext<'_>,
    held: &BTreeSet<String>,
    writer: &dyn LayerSynthesisWriter,
    updated_at: i64,
) -> Result<Option<usize>, StoreError> {
    if store.metadata(SYNTHESIS_PENDING_KEY)?.as_deref() != Some("1") {
        return Ok(None);
    }
    let count = synthesize_layer(store, ctx, held, writer)?;
    store.set_metadata(SYNTHESIS_PENDING_KEY, "0", updated_at)?;
    Ok(Some(count))
}
