// codechi:test rit
use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::Arc;

#[test]
fn lists_the_canonical_roots_held() {
    let tmp = TempDir::new("proj-roots");
    let table = OpenProjects::new(counting_opener(Arc::new(Counts::default())), None);
    drop(table.open(&tmp.join("missing/../.")).unwrap());
    assert_eq!(table.roots(), vec![tmp.path.clone()]);
}
