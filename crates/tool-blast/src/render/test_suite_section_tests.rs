// codechi:test zit
use super::test_suite_section::test_suite_section;
use crate::test_support::{hit, module};

#[test]
fn files_are_counted_once_and_sorted() {
    let first = module("t", vec![hit("x", "tests/b.rs"), hit("y", "tests/a.rs")]);
    let second = module("u", vec![hit("z", "tests/b.rs")]);
    assert_eq!(test_suite_section(&[first, second]), [
        "<details>",
        "<summary>2 test suites also reference this code</summary>",
        "",
        "3 symbols, kept out of the table so they cannot crowd out the areas a reviewer has to look at.",
        "",
        "- `tests/a.rs`",
        "- `tests/b.rs`",
        "",
        "</details>",
    ]);
}

#[test]
fn one_file_references_in_the_singular() {
    let lines = test_suite_section(&[module("t", vec![hit("x", "tests/a.rs")])]);
    assert_eq!(
        lines[1],
        "<summary>1 test suite also references this code</summary>"
    );
    assert_eq!(lines[3], "1 symbol, kept out of the table so they cannot crowd out the areas a reviewer has to look at.");
}
