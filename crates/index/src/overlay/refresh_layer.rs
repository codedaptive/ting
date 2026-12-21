use std::collections::BTreeSet;
use std::ops::ControlFlow::{Break, Continue};
use std::path::Path;

use super::base_owes_layer_synthesis::base_owes_layer_synthesis;
use ::resolve::synthesis::{
    layer_synthesis_unheld_inputs, refresh_layer_synthesis, SYNTHESIS_PENDING_KEY,
};
use ::resolve_base::store_context::StoreContext;
use ::store::{Store, StoreError};

pub(super) fn refresh_layer(
    handle: &Store,
    root: &Path,
    stamp: i64,
    base_changed: &BTreeSet<String>,
    read: &dyn Fn(&str) -> Option<String>,
    begin: &dyn Fn() -> Result<(), StoreError>,
    stop: &dyn Fn() -> bool,
) -> Result<bool, StoreError> {
    let mut pending = handle.own_metadata(SYNTHESIS_PENDING_KEY)?.as_deref() == Some("1");
    if !pending && !base_changed.is_empty() {
        if stop() {
            return Ok(true);
        }
        let held = handle.held_paths()?;
        let unheld = layer_synthesis_unheld_inputs(handle)?;
        let owed = base_owes_layer_synthesis(&held, &unheld, base_changed, &|path| {
            if stop() { None } else { read(path) }
        });
        if stop() {
            return Ok(true);
        }
        if owed {
            begin()?;
            handle.set_metadata(SYNTHESIS_PENDING_KEY, "1", stamp)?;
            pending = true;
        }
    }
    if pending {
        begin()?;
        return Ok(refresh_layer_synthesis(
            handle,
            &StoreContext::new(handle, root),
            stamp,
            base_changed,
            &mut || if stop() { Break(()) } else { Continue(()) },
        )?.is_break());
    }
    Ok(false)
}
