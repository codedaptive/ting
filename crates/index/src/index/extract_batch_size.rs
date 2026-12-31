pub(crate) fn extract_batch_size(hold: bool, files_per_batch: usize) -> usize {
    if hold {
        usize::MAX
    } else {
        files_per_batch.max(1)
    }
}
