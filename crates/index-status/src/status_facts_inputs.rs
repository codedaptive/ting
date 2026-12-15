//! `StatusFactsInputs`: the stored values the index status facts are read from.

use shared_model::FileRecord;

/// The raw metadata values, as stored, and the file records `assemble_index_status_facts` reads. `None` is a key
/// never set.
pub(crate) struct StatusFactsInputs<'a> {
    /// The `index_state` value.
    pub(crate) index_state: Option<&'a str>,
    /// The `indexed_with_version` value.
    pub(crate) indexed_with_version: Option<&'a str>,
    /// The `indexed_with_extraction_version` value.
    pub(crate) indexed_with_extraction_version: Option<&'a str>,
    /// The `frameworks_since_index` value.
    pub(crate) frameworks_since_index: Option<&'a str>,
    /// The `resolver_frameworks_at_index` value.
    pub(crate) resolver_frameworks_at_index: Option<&'a str>,
    /// The greatest file `indexed_at`, `None` with no file indexed.
    pub(crate) last_indexed_at: Option<i64>,
    /// Every file record.
    pub(crate) files: &'a [FileRecord],
}
