use ::host_lock::writer::RebuildInProgress;

pub(super) fn rebuild_kind_in_progress(kind: Option<RebuildInProgress>) -> bool {
    matches!(kind, Some(RebuildInProgress::OverFinishedIndex | RebuildInProgress::NotReadInTime))
}
