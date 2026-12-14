use ::source_data::ScanSkipStats;
use index_stamps::not_indexed_pairs;
use index_stamps::stamp_index_state;
use index_data::IndexResult;

fn writes_for(result: &IndexResult) -> Vec<(String, String)> {
    let mut writes = Vec::new();
    stamp_index_state(result, &mut |key, value| writes.push((key.into(), value.into())));
    writes
}

#[test]
fn failure_overrides_a_shortfall_and_completion_counts_all_four_outcomes() {
    for (success, discovered, state) in [(false, 5, "failed"), (true, 5, "partial"), (true, 4, "complete")] {
        let result: IndexResult = IndexResult {
            success,
            files_indexed: 1,
            files_unsupported: 1,
            files_skipped: 1,
            files_errored: 1,
            ..index_data::IndexResult::new(discovered, 0.0)
        };
        assert_eq!(writes_for(&result), [("index_state".into(), state.into())]);
    }
}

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

#[test]
fn rank_skips() {
    let mut stats = ScanSkipStats::default();
    assert_eq!(index_stamps::summarize_scan_skips(&stats), (None, None));
    for ext in ["a", "b", "c", "d", "e", "f"] {
        stats.unsupported_by_extension.insert(ext.into(), if ext == "f" { 2 } else { 1 });
    }
    let (total, top) = index_stamps::summarize_scan_skips(&stats);
    assert_eq!(total, Some(7));
    assert_eq!(top.unwrap().into_iter().map(|entry| entry.ext).collect::<Vec<_>>(), ["f", "a", "b", "c", "d"]);
}

#[test]
fn finish() {
    let graph = graph_memory::MemoryGraph::default();
    for count in [0, 1] {
        let result: IndexResult = IndexResult { success: true, files_indexed: count, ..index_data::IndexResult::new(count, 0.0) };
        let counts = not_indexed_pairs(&Default::default());
        let outcome = index_stamps::finish_index_build(&graph, "absent".as_ref(), None, Some("digest"),
            &[], &[], &[], &result, if count == 0 { &[] } else { &counts }, |pairs, removed| {
                assert_eq!(pairs.last(), Some(&("index_state", "complete")));
                assert!(pairs.contains(&(index_git::SCOPE_DIGEST_KEY, "digest")));
                assert_eq!(pairs.iter().any(|p| p.0 == index_git::INDEXED_WITH_VERSION_KEY), count > 0);
                assert_eq!(removed.is_empty(), count == 0);
                if count > 0 { assert_eq!(removed, index_stamps::NOT_INDEXED_REMOVED_KEYS); }
                Err("finish failed")
            });
        assert_eq!(outcome, Err("finish failed"));
    }
}
