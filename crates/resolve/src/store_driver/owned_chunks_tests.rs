// codechi:test rit
use super::owned_chunks::owned_chunks;
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};

fn reference(path: &str, name: &str, line: u32) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "source".into(),
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line,
        column: 1,
        file_path: Some(path.into()),
        language: None,
        candidates: None,
        row_id: None,
        ..Default::default()
    }
}

fn names(chunks: &[Vec<UnresolvedReference>]) -> Vec<Vec<&str>> {
    chunks.iter().map(|chunk| chunk.iter().map(|r| r.reference_name.as_str()).collect()).collect()
}

#[test]
fn empty_batch_gives_no_chunks() {
    assert!(owned_chunks(&[], 2).is_empty());
}

#[test]
fn chunks_copy_the_batch_in_order_splitting_a_long_run_only_between_sites() {
    let batch = [reference("a", "one", 1), reference("a", "two", 1), reference("b", "three", 1), reference("c", "four", 1)];
    assert_eq!(names(&owned_chunks(&batch, 2)), [vec!["one", "two"], vec!["three", "four"]]);
    assert_eq!(names(&owned_chunks(&batch, 1)), [vec!["one", "two"], vec!["three"], vec!["four"]]);
    let long_run = [reference("a", "one", 1), reference("a", "two", 2), reference("a", "three", 3), reference("b", "four", 1)];
    assert_eq!(names(&owned_chunks(&long_run, 2)), [vec!["one", "two"], vec!["three", "four"]]);
}
