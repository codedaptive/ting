use super::COLD_BUILD_FILES_PER_BATCH;

pub fn files_per_batch_or_cold(files_per_batch: usize) -> usize {
    match files_per_batch {
        0 => COLD_BUILD_FILES_PER_BATCH,
        explicit => explicit,
    }
}
