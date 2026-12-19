pub(crate) fn extract_batch_size(fresh: bool, files_per_batch: usize) -> usize {
    if fresh {
        usize::MAX
    } else {
        files_per_batch.max(1)
    }
}
