// codechi:test rit
use std::collections::HashMap;

use super::flush_bundles::flush_bundles;
use super::index_test_support::{empty_result, store_in, write};
use super::{extract_one, write_bundles, FileBundle, IndexPhase, IndexProgress};

#[test]
fn an_empty_buffer_writes_and_reports_nothing() {
    let (_dir, store) = store_in("flush-empty");
    let (mut result, mut written) = (empty_result(), 0);
    let mut reports = Vec::new();
    flush_bundles(
        &mut Vec::new(),
        &mut |bundles: &[FileBundle]| write_bundles(&store, bundles),
        &mut result,
        &mut written,
        &mut |p: &IndexProgress| reports.push(p.clone()),
    )
    .unwrap();
    assert!(reports.is_empty());
    assert_eq!((written, store.counts().unwrap().files), (0, 0));
}

#[test]
fn rit_a_buffer_is_written_counted_emptied_and_reported() {
    let (dir, store) = store_in("flush-two");
    write(&dir, "a.rs", "fn a() { b(); }\n");
    write(&dir, "b.rs", "fn b() {}\n");
    let mut buffer: Vec<_> = ["a.rs", "b.rs"]
        .iter()
        .map(|p| extract_one(&dir, p, &HashMap::new(), 1, &[]))
        .collect();
    let nodes: usize = buffer.iter().map(|b| b.nodes.len()).sum();
    let mut result = empty_result();
    result.files_discovered = 5;
    let mut written = 1;
    let mut reports = Vec::new();
    flush_bundles(
        &mut buffer,
        &mut |bundles: &[FileBundle]| write_bundles(&store, bundles),
        &mut result,
        &mut written,
        &mut |p: &IndexProgress| reports.push(p.clone()),
    )
    .unwrap();
    assert!(buffer.is_empty());
    assert_eq!(written, 3, "added to what was written before");
    assert_eq!(result.nodes_created, nodes);
    assert_eq!(store.counts().unwrap().nodes, nodes);
    assert_eq!(reports.len(), 1);
    assert_eq!(
        (reports[0].phase, reports[0].current, reports[0].total),
        (IndexPhase::Storing, 3, 5)
    );
}
