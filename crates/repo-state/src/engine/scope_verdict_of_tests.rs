// codechi:test zut
use std::path::Path;

use super::ScopeVerdict;
use crate::git::fake_vcs::FakeVcs;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::source_files::{build_scope_ignore_with, ScanConfig};

#[test]
fn scope_verdict_of_uses_the_supplied_source() {
    let root = Path::new("/scope-verdict-memory");
    let scan = ScanConfig { exclude: vec!["ignored/".into()], ..Default::default() };
    let python = "#!/usr/bin/env python3\n";
    for (path, content, expected) in [
        ("bin/run", python, ScopeVerdict::InScope),
        ("bin/run", "plain\n", ScopeVerdict::NotIndexable),
        ("ignored/run", python, ScopeVerdict::Ignored),
    ] {
        let fixture = FileSourceFixture {
            files: vec![(path.into(), content.as_bytes().to_vec())],
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, None, false);
        let scope = build_scope_ignore_with(&FakeVcs::default(), &files, root, &scan, Some(&[]));
        assert_eq!(ScopeVerdict::of(&files, path, root, None, &scope), expected, "{path}: {content:?}");
    }
}
