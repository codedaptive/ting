use ::builder::BuilderFreshness;

pub(super) fn watched_pending_files(freshness: Option<&BuilderFreshness>) -> Option<Vec<String>> {
    freshness
        .filter(|fresh| fresh.watching && fresh.caught_up && !fresh.recovering && fresh.degraded_reason.is_none())
        .map(|fresh| fresh.pending_files.clone())
}
