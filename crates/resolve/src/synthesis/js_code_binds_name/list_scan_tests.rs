// codechi:test rit
use super::list_scan::ListScan;

// list_scan.rs: a fresh scan has no failed heads and no `{}` or `[]` tables yet; the first walk that needs a table
// builds it.

#[test]
fn list_scan_starts_empty() {
    let scan = ListScan::default();
    // (field, entries or None for a table not built): every field of a fresh scan.
    let rows: [(&str, Option<usize>); 3] = [
        ("failed", Some(scan.failed.len())),
        ("braces", scan.braces.as_ref().map(Vec::len)),
        ("brackets", scan.brackets.as_ref().map(Vec::len)),
    ];
    let expected: [(&str, Option<usize>); 3] = [("failed", Some(0)), ("braces", None), ("brackets", None)];
    assert_eq!(rows, expected);
}
