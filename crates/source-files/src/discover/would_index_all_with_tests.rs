// codechi:test zit
use std::path::Path;

use super::{would_index_all_with, IndexAnswer, ScanConfig};
use ccvcslib::GitVcs;
use shared::test_support::{FileSourceFixture, MemoryFileSource};

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn would_index_all_with_classifies_paths_in_the_supplied_tree() {
        let root = Path::new("/nonexistent-tessera-discover/root");
        let fixture = FileSourceFixture {
            files: vec![
                (".gitignore".into(), b"ignored.rs\n".to_vec()),
                ("src/main.rs".into(), vec![]),
                ("ignored.rs".into(), vec![]),
                ("excluded.rs".into(), vec![]),
                ("notes.unknown".into(), vec![]),
            ],
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
        let config = ScanConfig { exclude: vec!["excluded.rs".into()], ..ScanConfig::default() };
        let cases = [
            ("src/main.rs", IndexAnswer::Indexed),
            ("missing.rs", IndexAnswer::Missing),
            ("src", IndexAnswer::NotAFile),
            ("ignored.rs", IndexAnswer::Ignored),
            ("excluded.rs", IndexAnswer::Excluded),
            ("notes.unknown", IndexAnswer::NotSource),
            ("../outside.rs", IndexAnswer::OutsideRoot),
        ];
        let answers = would_index_all_with(&GitVcs::default(), &files, root, &cases.map(|(path, _)| path), &config);
        assert_eq!(answers.len(), cases.len());
        for ((path, expected), actual) in cases.into_iter().zip(answers) {
            assert_eq!(actual, expected, "{path}");
        }
    }
}
