// codechi:test zit
use std::collections::BTreeMap;
use super::tally_by_extension::tally_by_extension;
use crate::database::test_store::file;

#[test]
fn tally_counts_by_extension_cases() {
    let cases: &[(&[&str], &[(&str, usize)])] = &[
        (&[], &[]),
        (&["src/A.RS", "b.rs", "archive.tar.gz", ".env", "dir.d/Makefile"], &[("gz", 1), ("rs", 2)]),
        (&[".foo.Rs", "foo."], &[("rs", 1)]),
    ];
    let mut failures = Vec::new();
    for (paths, expected) in cases {
        let files: Vec<_> = paths.iter().map(|path| file(path, path)).collect();
        let expected: BTreeMap<_, _> = expected.iter().map(|(key, count)| (key.to_string(), *count)).collect();
        let actual = tally_by_extension(&files);
        if actual != expected { failures.push(format!("{paths:?}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
