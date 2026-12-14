//! `NOT_INDEXED_REMOVED_KEYS`: the not-indexed keys a whole-tree walk's closing write removes.

use graph_data::status::NOT_INDEXED_IGNORED_PATHS_KEY;

/// The keys a whole-tree walk's closing write removes when its store call can remove keys: the retired
/// ignored-path count, so an index built earlier keeps no stale count beside the three it writes (server spec rule
/// 46).
pub const NOT_INDEXED_REMOVED_KEYS: &[&str] = &[NOT_INDEXED_IGNORED_PATHS_KEY];
