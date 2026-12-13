//! `ABANDON_MULTIPLIER`: how many budgets `run_watched_pool` waits on a head item before it abandons it.

/// The fork's `HARD_KILL_MULTIPLIER` (`4fdda779`, `src/extraction/parse-pool.ts`:76-87): the budget only marks an
/// item late, and a result that comes before three budgets is still taken; only an item silent for the whole
/// window is abandoned.
pub(crate) const ABANDON_MULTIPLIER: u32 = 3;
