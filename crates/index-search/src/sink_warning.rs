//! `sink_warning`: the warning a failed search sidecar call leaves in a result.

/// How every sidecar warning starts, so `is_sink_warning` can tell one from a result's other warnings.
pub(super) const SINK_WARNING_PREFIX: &str = "search sidecar: ";

/// The result warning for `step` (the call or the store read that failed) ending with `err`. An `err` that starts
/// with the prefix, as the search crate's own error texts do, loses that one copy before wrapping, so such a text
/// shows the prefix once. It says what the failure means for a reader, the sidecar behind the index, without promising
/// when that ends: the builder discards a sidecar a failed call left behind and the next open rebuilds it, but a
/// sidecar whose discard fails stays; a later open's check (`check_search`) rebuilds it when its stamp is not the
/// content revision, which fails while its path cannot be opened, and a full index's discard fails while it cannot
/// be deleted.
pub fn sink_warning(step: &str, err: &str) -> String {
    let err = err.strip_prefix(SINK_WARNING_PREFIX).unwrap_or(err);
    format!("{SINK_WARNING_PREFIX}{step} failed ({err}); search can miss recent changes until the sidecar is rebuilt")
}
