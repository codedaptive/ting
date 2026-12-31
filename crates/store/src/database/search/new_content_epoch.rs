use super::new_content_epoch_suffix::new_content_epoch_suffix;

pub(in crate::database) fn new_content_epoch(revision: u64) -> String {
    format!("{revision}-{}", new_content_epoch_suffix())
}
