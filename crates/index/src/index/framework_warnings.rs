use super::frameworks_not_read::FRAMEWORKS_NOT_READ;

pub(crate) fn framework_warnings(not_read: bool) -> Vec<String> {
    not_read.then(|| FRAMEWORKS_NOT_READ.to_string()).into_iter().collect()
}
