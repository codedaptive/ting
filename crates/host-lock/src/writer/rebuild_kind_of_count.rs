use super::RebuildInProgress;

pub(super) fn rebuild_kind_of_count<E>(count: Result<u64, E>, is_busy: impl Fn(&E) -> bool) -> RebuildInProgress {
    match count {
        Ok(0) => RebuildInProgress::FirstBuild,
        Ok(_) => RebuildInProgress::OverFinishedIndex,
        Err(e) if is_busy(&e) => RebuildInProgress::NotReadInTime,
        Err(_) => RebuildInProgress::OverFinishedIndex,
    }
}
