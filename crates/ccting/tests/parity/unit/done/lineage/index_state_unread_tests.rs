use crate::done::lineage::index_state_unread;

#[test]
fn index_state_unread_reads_the_late_parts() {
    let listed = "{\"notReadInTime\":[\"lineage\",\"indexState\"]}\n--- exit 0 ---\n";
    let other = "{\"notReadInTime\":[\"lineage\"]}\n--- exit 0 ---\n";
    let mut failed = Vec::new();
    for (case, raw, part, want) in [
        ("the part is listed", listed, "indexState", true),
        ("another listed part", listed, "lineage", true),
        ("the part is not listed", other, "indexState", false),
        (
            "no notReadInTime",
            "{\"indexState\":[{\"generation\":1}]}\n--- exit 0 ---\n",
            "indexState",
            false,
        ),
        ("not JSON", "Index: abc write 3\n--- exit 0 ---\n", "indexState", false),
    ] {
        if index_state_unread(raw, part) != want {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failing rows: {failed:?}");
}
