// codechi:test zut
use std::collections::BTreeSet;

use crate::discover::collapse_ignored_listing;

#[test]
fn collapse_ignored_listing_keeps_only_counted_entries() {
    let cases: &[(&str, &[&str], &str, &[&str])] = &[
        (
            "flat entries with trailing slashes",
            &["flat/", "flat/a.tmp/", "flat/b.tmp/", "top.log/"],
            ".ccting",
            &["flat/a.tmp/", "flat/b.tmp/", "top.log/"],
        ),
        ("matched folder", &["build/"], ".ccting", &["build/"]),
        ("nested", &["a/", "a/b/", "a/b/c.log"], ".ccting", &["a/b/c.log"]),
        (
            "metadata components and duplicates",
            &[".ccting/", ".ccting-wsl/x", ".codegraph/", ".codegraph-wsl/x", "sub/.git/x", "keep.log", "keep.log"],
            ".idx",
            &["keep.log"],
        ),
        ("custom index folder passed", &[".idx/", "sub/.idx/x", "keep.log"], ".idx", &["keep.log"]),
        ("custom index folder not passed", &[".idx/", "keep.log"], ".ccting", &[".idx/", "keep.log"]),
        ("empty", &[], ".ccting", &[]),
        ("shared prefix sibling", &["a/", "ab/x"], ".ccting", &["a/", "ab/x"]),
    ];
    for (name, entries, folder, expected) in cases {
        let expected: BTreeSet<String> = expected.iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(collapse_ignored_listing(entries.iter().copied(), folder), expected, "{name}");
    }
}
