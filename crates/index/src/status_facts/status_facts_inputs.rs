use ::shared::IndexHealth;

pub(crate) struct StatusFactsInputs<'a> {
    pub(crate) index_state: Option<&'a str>,
    pub(crate) indexed_with_version: Option<&'a str>,
    pub(crate) indexed_with_extraction_version: Option<&'a str>,
    pub(crate) frameworks_since_index: Option<&'a str>,
    pub(crate) resolver_frameworks_at_index: Option<&'a str>,
    pub(crate) resolver_frameworks_now: Option<&'a str>,
    pub(crate) last_indexed_at: Option<i64>,
    pub(crate) health: IndexHealth,
}
