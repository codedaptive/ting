// codechi:test zut
use super::extract_batch_size::extract_batch_size;

#[test]
fn held_extraction_defers_writes_and_streamed_extraction_writes_per_batch() {
    let rows = [
        ("held, batch 200", true, 200, usize::MAX),
        ("held, batch 0", true, 0, usize::MAX),
        ("streamed, batch 200", false, 200, 200),
        ("streamed, batch 0", false, 0, 1),
    ];
    for (row, hold, files_per_batch, expected) in rows {
        assert_eq!(extract_batch_size(hold, files_per_batch), expected, "row: {row}");
    }
}
