use super::ParallelResolve;

pub(super) fn pool_up_front(options: ParallelResolve, total: usize, files: Option<&[String]>) -> bool {
    options.workers >= 2 && total >= options.min_refs && !matches!(files, Some([]))
}
