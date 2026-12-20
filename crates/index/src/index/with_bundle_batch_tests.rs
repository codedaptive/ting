// codechi:test zit
use super::with_bundle_batch::with_bundle_batch;

#[test]
fn nothing_gives_an_empty_batch() {
    let empty = with_bundle_batch(&[], |batch| batch.nodes.len() + batch.edges.len() + batch.files.len());
    assert_eq!(empty, 0);
}
