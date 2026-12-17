//! `refresh_synthesis`: the gated synthesis entry for a sync; `run_sync` (`crates/index/src/engine/run_sync.rs`)
//! calls it through `refresh_step` after the sweep of a sync that resolved (fork 4fdda779, src/index.ts:1816-1834,
//! 1939-1949, 1981-1986).

use crate::synthesize_store::synthesize_store;
use resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use ::resolve_base_store::StoreContext;
use graph_data::GraphError;
use graph_api::{IndexRead, SyncReads, MetadataWrites, SynthesisWrites};

/// When `SYNTHESIS_PENDING_KEY` is `"1"`, rerun `synthesize_store`, set the key to `"0"` at `updated_at` and return
/// the edge count; otherwise write nothing and return `None`. An error leaves the key at `"1"`, so a later call
/// retries (the fork's throw skips its `setMetadata('synthesis_pending', '0')`). Runs at once, as the fork does with
/// `CODEGRAPH_SYNTH_MIN_INTERVAL_MS` unset; that opt-in hold (src/index.ts:1826-1828, 1906-1907, 1939-1950) is
/// scheduling, the caller's.
pub fn refresh_synthesis(
    store: &(impl IndexRead + SyncReads + MetadataWrites + SynthesisWrites),
    ctx: &StoreContext<'_>,
    updated_at: i64,
) -> Result<Option<usize>, GraphError> {
    if store.metadata(SYNTHESIS_PENDING_KEY)?.as_deref() != Some("1") {
        return Ok(None);
    }
    let count = synthesize_store(store, ctx)?;
    store.set_metadata(SYNTHESIS_PENDING_KEY, "0", updated_at)?;
    Ok(Some(count))
}
