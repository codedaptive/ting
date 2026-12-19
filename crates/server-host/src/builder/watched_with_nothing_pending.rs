use super::watched_pending_files::watched_pending_files;
use ::builder::BuilderFreshness;

pub(super) fn watched_with_nothing_pending(freshness: Option<&BuilderFreshness>) -> bool {
    watched_pending_files(freshness).is_some_and(|pending| pending.is_empty())
}
