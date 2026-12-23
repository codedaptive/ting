// codechi:test zut
use std::path::Path;

use shared::test_support::{FileSourceFixture, MemoryFileSource};

use super::{parse_check_with, ParseCheckAnswer, UnsupportedReason};

#[test]
fn parse_check_with_uses_the_supplied_theme_markers() {
    let root = Path::new("/nonexistent-tessera-parse-check/theme");
    for (markers, expected) in [
        (vec![], ParseCheckAnswer::Unsupported(UnsupportedReason::NotParsed)),
        (
            vec![("layout/theme.liquid".into(), vec![])],
            ParseCheckAnswer::Unsupported(UnsupportedReason::SeveralTrees),
        ),
        (
            vec![("config/settings_schema.json".into(), vec![])],
            ParseCheckAnswer::Unsupported(UnsupportedReason::SeveralTrees),
        ),
    ] {
        let fixture = FileSourceFixture {
            files: markers,
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
        assert_eq!(parse_check_with(&files, "templates/index.json", "{}", None, Some(root)), expected);
    }
}
