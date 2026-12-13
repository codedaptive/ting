//! `IDLE_EVERY_BATCHES`: how often a pooled run holds the pool idle.

/// While a pool lives, at least every this many batches ends at the pool-idle boundary (`run_batch`): `read_ahead`
/// begins no next batch when the batch it reads behind would be this many since the cadence last held it idle. The
/// fork's `RECYCLE_EVERY_BATCHES` (index.ts:2848, 2982, 3037) sets this cadence for recycling its workers' connections;
/// Tessera's readers have no recycle, so the cadence exists only so that the boundary is reached between dependents
/// batches, for the WAL fold (`Store::fold_wal`) the writer runs there. It changes when a batch is begun, never what
/// any batch resolves to.
pub(crate) const IDLE_EVERY_BATCHES: usize = 8;
