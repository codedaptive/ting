use std::collections::BTreeSet;
use std::ops::ControlFlow;

use super::{synthesize_layer, SYNTHESIS_PENDING_KEY};
use ::resolve_base::store_context::StoreContext;
use ::store::{Store, StoreError};

pub fn refresh_layer_synthesis(
    store: &Store,
    ctx: &StoreContext<'_>,
    updated_at: i64,
    base_changed: &BTreeSet<String>,
    stop: &mut dyn FnMut() -> ControlFlow<()>,
) -> Result<ControlFlow<(), Option<usize>>, StoreError> {
    if store.own_metadata(SYNTHESIS_PENDING_KEY)?.as_deref() != Some("1") {
        return Ok(ControlFlow::Continue(None));
    }
    if stop().is_break() {
        return Ok(ControlFlow::Break(()));
    }
    let count = synthesize_layer(store, ctx, updated_at, base_changed)?;
    store.set_metadata(SYNTHESIS_PENDING_KEY, "0", updated_at)?;
    Ok(ControlFlow::Continue(Some(count)))
}
