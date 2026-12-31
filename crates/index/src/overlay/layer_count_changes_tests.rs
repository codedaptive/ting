// codechi:test rit
use super::folder_sparseness::FolderSparseness;
use super::layer_count_changes::layer_count_changes;
use ::source_files::ScanSkipStats;

#[test]
fn layer_count_changes_writes_removes_or_leaves_the_counts() {
    let stats =
        ScanSkipStats { passed_over_code: 1, passed_over_data: 3, ignored_paths: 2, ..ScanSkipStats::default() };
    // (row, sparseness, the pairs written, the keys removed)
    #[rustfmt::skip]
    let rows: [(&str, FolderSparseness, Vec<(&str, String)>, &[&str]); 3] = [
        ("whole writes the three counts and removes the retired one", FolderSparseness::Whole,
            vec![
                ("not_indexed_passed_over", "1".to_string()),
                ("not_indexed_passed_over_data", "3".to_string()),
                ("not_indexed_ignored_data", "2".to_string()),
            ],
            &["not_indexed_ignored_paths"]),
        ("sparse writes none and removes all four", FolderSparseness::Sparse,
            vec![],
            &["not_indexed_passed_over", "not_indexed_passed_over_data", "not_indexed_ignored_data", "not_indexed_ignored_paths"]),
        ("unknown leaves them as they were", FolderSparseness::Unknown, vec![], &[]),
    ];
    for (row, sparseness, written, removed) in rows {
        let (counts, removing) = layer_count_changes(sparseness, &stats);
        assert_eq!(counts, written, "{row}");
        assert_eq!(removing, removed, "{row}");
    }
}
