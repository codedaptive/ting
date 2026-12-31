// codechi:test rit
use super::not_indexed_pairs::not_indexed_pairs;
use ::source_files::ScanSkipStats;

#[test]
fn not_indexed_pairs_records_code_passed_over_data_passed_over_and_ignored_paths() {
    // (row, passed over code, passed over data, ignored paths, the three values in key order)
    #[rustfmt::skip]
    let rows: [(&str, usize, usize, usize, [&str; 3]); 4] = [
        ("an empty walk records zeros", 0, 0, 0, ["0", "0", "0"]),
        ("two code files passed over", 2, 0, 0, ["2", "0", "0"]),
        ("four data files passed over", 0, 4, 0, ["0", "4", "0"]),
        ("one code, three data, five ignored", 1, 3, 5, ["1", "3", "5"]),
    ];
    for (row, code, data, ignored, [code_value, data_value, ignored_value]) in rows {
        let stats = ScanSkipStats {
            passed_over_code: code,
            passed_over_data: data,
            ignored_paths: ignored,
            ..ScanSkipStats::default()
        };
        assert_eq!(
            not_indexed_pairs(&stats),
            [
                ("not_indexed_passed_over", code_value.to_string()),
                ("not_indexed_passed_over_data", data_value.to_string()),
                ("not_indexed_ignored_data", ignored_value.to_string()),
            ],
            "{row}"
        );
    }
}
