use super::hold::Hold;
use super::BuilderFreshness;

pub(super) fn freshness_of(key: &str, hold: &Hold) -> BuilderFreshness {
    let watch = hold.watch.as_ref();
    BuilderFreshness {
        root: key.to_string(),
        watching: watch.is_some_and(|w| w.is_active()),
        caught_up: hold.caught_up && !hold.catch_up_owed,
        degraded_reason: watch.and_then(|w| w.degraded_reason()),
        recovering: watch.is_some_and(|w| w.is_recovering_from_lock()),
        pending_files: watch.map(|w| w.pending_files().into_iter().map(|file| file.path).collect()).unwrap_or_default(),
    }
}
