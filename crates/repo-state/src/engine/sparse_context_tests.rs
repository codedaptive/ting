// codechi:test zut
use std::path::Path;

use super::sparse_context::sparse_context;
use crate::fake_vcs::FakeVcs;

#[test]
fn sparse_context_of_a_folder_without_a_working_copy_is_the_folder() {
    let root = Path::new("plain/sub");
    assert_eq!(sparse_context(&FakeVcs::default(), root), (root.to_owned(), String::new()));
}
