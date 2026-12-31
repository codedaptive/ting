// codechi:test zut
//! The dominant result retains the runner-up separately, including a zero count.
use super::DominantFileResult;
#[test]
fn dominant_result_keeps_the_two_counts() {
    let result = DominantFileResult {
        file_path: "core.ts".into(),
        edge_count: 40,
        next_edge_count: 0,
    };
    assert_eq!(result.clone(), result);
    assert_eq!((result.edge_count, result.next_edge_count), (40, 0));
}
