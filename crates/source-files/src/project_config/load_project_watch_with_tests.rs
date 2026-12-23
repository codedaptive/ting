// codechi:test zut
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

use super::project_config_test_support::cache_lock;
use crate::{load_project_watch_with, ProjectWatch};

#[test]
fn watch_setting_comes_from_the_supplied_source() {
    let _guard = cache_lock();
    let root = Path::new("/nonexistent-tessera-watch/root");
    for (text, expected) in [
        (None, ProjectWatch::Absent),
        (Some(r#"{"watch":"auto"}"#), ProjectWatch::Auto),
        (Some(r#"{"watch":"filesystem"}"#), ProjectWatch::Filesystem),
        (Some(r#"{"watch":"vcs"}"#), ProjectWatch::Vcs),
        (Some(r#"{"watch":"VCS"}"#), ProjectWatch::Other("VCS".into())),
        (Some(r#"{"watch":" vcs"}"#), ProjectWatch::Other(" vcs".into())),
        (Some(r#"{"watch":1}"#), ProjectWatch::Other("1".into())),
        (Some(r#"{"watch":true}"#), ProjectWatch::Other("true".into())),
        (Some(r#"{"include":["src/"]}"#), ProjectWatch::Absent),
    ] {
        let fixture = FileSourceFixture {
            files: text.into_iter().map(|s| ("ccting.json".into(), s.as_bytes().to_vec())).collect(),
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
        assert_eq!(load_project_watch_with(&files, root), expected, "{text:?}");
    }
}
