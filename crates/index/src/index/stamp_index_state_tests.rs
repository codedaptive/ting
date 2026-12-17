// codechi:test zit
use super::stamp_index_state;
use crate::{new_index_result, IndexResult};

fn writes_for(result: &IndexResult) -> Vec<(String, String)> {
    let mut writes = Vec::new();
    stamp_index_state(result, &mut |key, value| writes.push((key.into(), value.into())));
    writes
}

#[test]
fn zut_failed_takes_precedence_over_a_shortfall() {
    // 4fdda779 src/index.ts:921-928
    let result = IndexResult { success: false, files_indexed: 1, ..new_index_result(4, 0.0) };
    assert_eq!(writes_for(&result), [("index_state".into(), "failed".into())]);
}

#[test]
fn zut_success_with_unaccounted_files_is_partial() {
    // 4fdda779 src/index.ts:924-928
    let result = IndexResult {
        success: true, files_indexed: 1, files_unsupported: 1, files_skipped: 1, files_errored: 1,
        ..new_index_result(5, 0.0)
    };
    assert_eq!(writes_for(&result), [("index_state".into(), "partial".into())]);
}

#[test]
fn zut_success_accounts_for_all_four_file_outcomes() {
    // 4fdda779 src/index.ts:924-937 (Tessera counts unsupported separately).
    let result = IndexResult {
        success: true, files_indexed: 1, files_unsupported: 1, files_skipped: 1, files_errored: 1,
        ..new_index_result(4, 0.0)
    };
    assert_eq!(writes_for(&result), [("index_state".into(), "complete".into())]);
}

#[test]
fn zut_success_with_more_accounted_than_discovered_is_complete() {
    // 4fdda779 src/index.ts:924-937
    let result = IndexResult { success: true, files_indexed: 2, ..new_index_result(1, 0.0) };
    assert_eq!(writes_for(&result), [("index_state".into(), "complete".into())]);
}

#[test]
fn zut_success_with_no_files_is_complete() {
    // 4fdda779 src/index.ts:924-937
    let result = IndexResult { success: true, ..new_index_result(0, 0.0) };
    assert_eq!(writes_for(&result), [("index_state".into(), "complete".into())]);
}
