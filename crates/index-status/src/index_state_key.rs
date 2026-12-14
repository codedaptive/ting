//! `INDEX_STATE_KEY`: the metadata key of how the last full index run ended.

/// The store metadata key holding the last full index run's state (the fork's `index_state`, same name, so the values
/// mean the same: `4fdda779`, `src/index.ts`:2185). `index_repo` writes it: `indexing` before its extraction writes, then
/// `complete`, `partial` or `failed` at the end; a whole-tree sync that succeeds sets an `indexing` it finds to
/// `complete` (`src/index.ts`:713, 920-940, 1866-1868).
pub const INDEX_STATE_KEY: &str = "index_state";

/// The store metadata key holding the JSON list of framework names, sorted, that the last full index extracted every
/// file with (the fork's `frameworks_at_index`, same name, so the values mean the same: `4fdda779`,
/// `src/index.ts`:151-152). A sync compares the frameworks it detects against it.
pub const FRAMEWORKS_AT_INDEX_KEY: &str = "frameworks_at_index";

/// The store metadata key holding `{ added, removed }`, the frameworks a sync detected since the last full index
/// (the fork's `frameworks_since_index`, same name, so the values mean the same: `4fdda779`, `src/index.ts`:157).
/// A successful `index_repo` clears it to "", and a sync that detects frameworks records the change against
/// `frameworks_at_index` (`src/index.ts`:1049, 1065-1078).
pub const FRAMEWORKS_SINCE_INDEX_KEY: &str = "frameworks_since_index";

/// The store metadata key holding the JSON list of framework names the resolver detected at the last full index (the
/// fork's `resolver_frameworks_at_index`, same name, so the values mean the same: `4fdda779`, `src/index.ts`:165).
/// A successful `index_repo` writes it (`src/index.ts`:1050).
pub const RESOLVER_FRAMEWORKS_AT_INDEX_KEY: &str = "resolver_frameworks_at_index";
