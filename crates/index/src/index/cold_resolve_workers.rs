pub(crate) fn cold_resolve_workers(parallel_resolve: bool, resolve_workers: Option<usize>, available: usize) -> usize {
    if !parallel_resolve {
        return 1;
    }
    match resolve_workers {
        Some(workers) => workers.clamp(1, 16),
        None => available.saturating_sub(1).clamp(2, 16),
    }
}
