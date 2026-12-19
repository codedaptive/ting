// codechi:test zut
use super::extract_batch_size::extract_batch_size;

#[test]
fn a_cold_build_never_writes_during_extraction_and_a_rebuild_writes_per_batch() {
    let rows = [
        ("cold, batch 200", true, 200, usize::MAX),
        ("cold, batch 0", true, 0, usize::MAX),
        ("rebuild, batch 200", false, 200, 200),
        ("rebuild, batch 0", false, 0, 1),
    ];
    for (row, fresh, files_per_batch, expected) in rows {
        assert_eq!(extract_batch_size(fresh, files_per_batch), expected, "row: {row}");
    }
}
