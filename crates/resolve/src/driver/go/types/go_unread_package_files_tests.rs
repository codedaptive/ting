// codechi:test rit
use super::go_types_fixture::go_project;
use super::go_unread_package_files;
use crate::driver::go::GoMemo;

#[test]
fn lists_the_non_test_files_without_a_file_node() {
    // Fork name-matcher.ts:27044-27072.
    let (ctx, go) = (go_project(), GoMemo::default());
    let rows: [(&str, &[&str]); 3] = [("store", &["store/huge.go"]), ("model", &[]), ("nowhere", &[])];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(dir, want)| {
            let got = go_unread_package_files(dir, &ctx, &go);
            (got.as_slice() != *want).then(|| format!("{dir}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
