use ::builder::BuilderFreshness;

pub(super) fn watched_with_nothing_pending(freshness: Option<&BuilderFreshness>) -> bool {
    freshness.is_some_and(|fresh| {
        fresh.watching && !fresh.recovering && fresh.degraded_reason.is_none() && fresh.pending_files.is_empty()
    })
}
