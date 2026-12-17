// codechi:test zit
use super::stamp_index_build::stamp_index_build;
use crate::{IndexResult, ResolutionOutcome};

fn writes_for(result: &IndexResult) -> Vec<(String, String)> {
    let mut writes = Vec::new();
    stamp_index_build(result, &mut |key, value| {
        writes.push((key.to_owned(), value.to_owned()));
    });
    writes
}

#[test]
fn successful_build_stamps_versions_in_order() {
    let mut result = crate::new_index_result(1, 0.0);
    result.success = true;
    result.files_indexed = 1;

    let writes = writes_for(&result);
    assert_eq!(crate::INDEXED_WITH_VERSION_KEY, "indexed_with_version");
    assert_eq!(crate::INDEXED_WITH_EXTRACTION_VERSION_KEY, "indexed_with_extraction_version");
    assert_eq!(writes.len(), 2);
    assert_eq!(writes[0].0, "indexed_with_version");
    assert_eq!(writes[0].1, env!("CARGO_PKG_VERSION"));
    assert!(!writes[0].1.is_empty());
    let parts: Vec<_> = writes[0].1.split('.').collect();
    assert!(parts.len() >= 2);
    assert!(parts.iter().all(|part| part.parse::<u64>().is_ok()));
    assert_eq!(writes[1].0, "indexed_with_extraction_version");
    assert_eq!(writes[1].1, "28");
}

#[test]
fn successful_build_with_no_indexed_files_does_not_stamp() {
    let mut result = crate::new_index_result(0, 0.0);
    result.success = true;
    result.files_indexed = 0;

    assert!(writes_for(&result).is_empty());
}

#[test]
fn cancelled_build_with_indexed_files_does_not_stamp() {
    let mut result = crate::new_index_result(3, 0.0);
    result.success = false;
    result.cancelled = true;
    result.files_indexed = 3;

    assert!(writes_for(&result).is_empty());
}

#[test]
fn failed_resolution_with_indexed_files_does_not_stamp() {
    let mut result = crate::new_index_result(3, 0.0);
    result.success = false;
    result.resolution = ResolutionOutcome::Failed { error: "x".into() };
    result.files_indexed = 3;

    assert!(writes_for(&result).is_empty());
}

#[test]
fn successful_build_with_many_files_stamps_only_once() {
    let mut result = crate::new_index_result(250, 0.0);
    result.success = true;
    result.files_indexed = 250;

    assert_eq!(writes_for(&result).len(), 2);
}
