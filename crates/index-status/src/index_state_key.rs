//! `INDEX_STATE_KEY`: the metadata key of how the last full index run ended.

/// The store metadata key holding the last full index run's state (the fork's `index_state`, same name, so the values
/// mean the same: `4fdda779`, `src/index.ts`:2185). `index_repo` writes it: `indexing` before its extraction writes, then
/// `complete`, `partial` or `failed` at the end; a whole-tree sync that succeeds sets an `indexing` it finds to
/// `complete` (`src/index.ts`:713, 920-940, 1866-1868).
pub const INDEX_STATE_KEY: &str = "index_state";

/// The store metadata key holding how many paths the last whole-tree walk left out because something ignores them
/// (`ScanSkipStats::ignored_paths`; a folder ignored whole counts once), as a decimal string, "0" when none. Every
/// ignored path counts as data, whatever its extension (server spec rule 46). Cold builds, whole-tree syncs,
/// whole-tree folds and layer builds write it in their closing write, layer builds only when `folder_is_sparse` says
/// the folder holds the whole tree; a sparse layer's walk removes it.
pub const NOT_INDEXED_IGNORED_DATA_KEY: &str = "not_indexed_ignored_data";

/// The store metadata key holding the JSON list of framework names, sorted, that the last full index extracted every
/// file with (the fork's `frameworks_at_index`, same name, so the values mean the same: `4fdda779`,
/// `src/index.ts`:151-152). A sync compares the frameworks it detects against it.
pub const FRAMEWORKS_AT_INDEX_KEY: &str = "frameworks_at_index";

/// The store metadata key holding how many data, config, markup or prose files the last whole-tree walk passed over
/// for their extension (`ScanSkipStats::passed_over_data`), as a decimal string, "0" when none. Cold builds,
/// whole-tree syncs, whole-tree folds and layer builds write it in their closing write, layer builds only when
/// `folder_is_sparse` says the folder holds the whole tree; a sparse layer's walk removes it (server spec rule 46).
pub const NOT_INDEXED_PASSED_OVER_DATA_KEY: &str = "not_indexed_passed_over_data";

/// The retired store metadata key "not_indexed_ignored_paths". Nothing writes it: `NOT_INDEXED_IGNORED_DATA_KEY`
/// holds the ignored-path count (server spec rule 46). It exists so the closing writes can delete it, leaving an
/// index built earlier no stale count: whole-tree closing writes that can remove keys delete it, and so does a sparse
/// layer's walk.
pub const NOT_INDEXED_IGNORED_PATHS_KEY: &str = "not_indexed_ignored_paths";

/// The store metadata key holding how many source files the last whole-tree walk passed over for their extension
/// (`ScanSkipStats::passed_over_code`: server spec rule 46's files in a language Ting does not parse; names with no
/// extension and dotfiles are not tallied by discovery), as a decimal string, "0" when none. Data files passed over
/// go under `NOT_INDEXED_PASSED_OVER_DATA_KEY`. Cold builds, whole-tree syncs, whole-tree folds and layer builds
/// write it in their closing write, layer builds only when `folder_is_sparse` says the folder holds the whole tree; a
/// sparse layer's walk removes it.
pub const NOT_INDEXED_PASSED_OVER_KEY: &str = "not_indexed_passed_over";

/// The store metadata key holding `{ added, removed }`, the frameworks a sync detected since the last full index
/// (the fork's `frameworks_since_index`, same name, so the values mean the same: `4fdda779`, `src/index.ts`:157).
/// A successful `index_repo` clears it to "", and a sync that detects frameworks records the change against
/// `frameworks_at_index` (`src/index.ts`:1049, 1065-1078).
pub const FRAMEWORKS_SINCE_INDEX_KEY: &str = "frameworks_since_index";

/// The store metadata key holding the JSON list of framework names the resolver detected at the last full index (the
/// fork's `resolver_frameworks_at_index`, same name, so the values mean the same: `4fdda779`, `src/index.ts`:165).
/// A successful `index_repo` writes it (`src/index.ts`:1050).
pub const RESOLVER_FRAMEWORKS_AT_INDEX_KEY: &str = "resolver_frameworks_at_index";
