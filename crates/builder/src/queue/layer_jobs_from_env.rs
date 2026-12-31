pub(super) const DEFAULT_LAYER_JOBS: usize = 2;

pub(crate) fn layer_jobs_from_env(lookup: impl FnOnce(&str) -> Option<String>) -> usize {
    lookup("CCTING_LAYER_JOBS")
        .and_then(|value| value.parse().ok())
        .filter(|&n| n > 0)
        .unwrap_or(DEFAULT_LAYER_JOBS)
}
