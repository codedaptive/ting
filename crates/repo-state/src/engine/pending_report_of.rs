use super::{PendingChangeCounts, PendingChangeReport, SparseNotRead};

pub(super) fn pending_report_of<E>(
    counts: Result<Result<PendingChangeCounts, E>, SparseNotRead>,
    sparse_unread: bool,
) -> Result<PendingChangeReport, E> {
    match counts {
        Ok(counts) => Ok(PendingChangeReport { counts: counts?, sparse_unread }),
        Err(SparseNotRead) => Ok(PendingChangeReport {
            counts: PendingChangeCounts::default(),
            sparse_unread: true,
        }),
    }
}
