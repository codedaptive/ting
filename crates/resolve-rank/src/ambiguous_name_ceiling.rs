//! `AMBIGUOUS_NAME_CEILING`: above this many same-named definitions no proximity score picks the true one.

/// Above this many same-named candidates name matching declines (the fork's default `AMBIGUOUS_NAME_CEILING`, #999):
/// picking one among thousands by directory proximity is unreliable and costs O(K) per reference. The precise
/// strategies (qualified name, import, class name) still run and can resolve a ubiquitous name.
pub const AMBIGUOUS_NAME_CEILING: usize = 500;
