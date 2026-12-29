// codechi:test zut
use super::pending_report_of::pending_report_of;
use super::{PendingChangeCounts, PendingChangeReport, SparseNotRead};

#[test]
fn pending_report_of_keeps_counts_and_errors_and_marks_an_unread_view() {
    let counted = PendingChangeCounts { added: 1, modified: 2, removed: 3 };
    for (row, counts, sparse_unread, expected) in [
        (
            "counted",
            Ok(Ok(counted)),
            false,
            Ok(PendingChangeReport {
                counts: PendingChangeCounts { added: 1, modified: 2, removed: 3 },
                sparse_unread: false,
            }),
        ),
        (
            "counted with unread view",
            Ok(Ok(counted)),
            true,
            Ok(PendingChangeReport {
                counts: PendingChangeCounts { added: 1, modified: 2, removed: 3 },
                sparse_unread: true,
            }),
        ),
        ("count failed", Ok(Err("count failed")), false, Err("count failed")),
        (
            "view not read",
            Err(SparseNotRead),
            false,
            Ok(PendingChangeReport {
                counts: PendingChangeCounts { added: 0, modified: 0, removed: 0 },
                sparse_unread: true,
            }),
        ),
    ] {
        assert_eq!(pending_report_of(counts, sparse_unread), expected, "{row}");
    }
}
